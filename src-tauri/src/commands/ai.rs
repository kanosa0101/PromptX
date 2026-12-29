//! AI 优化命令
//!
//! 桌面端全自动流程（AI 请求由前端 webview 发起，Rust 侧不引入 HTTP 依赖）：
//! 全局快捷键（主窗口隐藏、焦点仍在原应用）→ 模拟 Ctrl+C 截取选中文本
//! → 通过事件通知前端 → 前端调用 OpenAI 兼容接口完成优化
//! → invoke 写回剪贴板并模拟 Ctrl+V 贴回原位 → 恢复原剪贴板
//! → 结果存入「AI 优化」历史空间。

use crate::commands::clipboard::{simulate_copy, simulate_paste_with_mode};
use crate::models::{Prompt, Space, AI_HISTORY_SPACE_ID};
use crate::services::clipboard_monitor::suppress_capture_for;
use crate::services::paste_rules::{foreground_process_name, should_use_ctrl_shift_v};
use crate::AppState;
use chrono::Utc;
use parking_lot::Mutex;
use std::time::Duration;
use tauri::{Emitter, Manager, State};
use tauri_plugin_clipboard_manager::ClipboardExt;
use uuid::Uuid;

/// 模拟按键后等待系统/应用响应的间隔
const _COPY_DELAY_MS: u64 = 250;
const PASTE_DELAY_MS: u64 = 50;
/// 会话有效期：超时的残留会话视为已失败，允许新触发覆盖
// 预览确认模式下用户查看结果后才应用，会话存活窗口需覆盖这段等待
const SESSION_STALE_MS: u64 = 300_000;
/// 截取哨兵：模拟 Ctrl+C 前写入剪贴板，用于确定性判定是否复制到了新内容
const SENTINEL: &str = " ";
/// 「AI 优化」历史空间条数上限（防止数据文件无限膨胀）
const MAX_AI_HISTORY: usize = 200;

/// 剪贴板优化进行中的标记（同一时刻至多一个）
static CLIPBOARD_IN_FLIGHT: Mutex<Option<std::time::Instant>> = Mutex::new(None);
/// 剪贴板优化的原文（用于历史记录标题）
static CLIPBOARD_ORIGINAL: Mutex<Option<String>> = Mutex::new(None);

/// 优化会话：截取到的选中文本与截取前的剪贴板内容
struct OptimizeSession {
    original_clipboard: Option<String>,
    selected_text: String,
    created_at: std::time::Instant,
    /// 截取时刻的前台窗口（贴回前恢复焦点，防止 AI 等待期间焦点漂移）
    foreground: Option<isize>,
}

/// 进行中的优化会话（同一时刻至多一个）
static OPTIMIZE_SESSION: Mutex<Option<OptimizeSession>> = Mutex::new(None);

/// 轻量诊断日志（后台全自动流程无 UI，故障时需要可追溯）
/// Rust 侧直接写；前端通过 ai_debug_log 命令写入（带 [FE] 前缀）
/// 超过 1MB 轮转一份（.1），避免长期使用无限膨胀
pub fn debug_log(msg: &str) {
    let ts = chrono::Local::now().format("%m-%d %H:%M:%S%.3f");
    let line = format!("[{}] {}\n", ts, msg);
    let path = std::env::temp_dir().join("promptx-ai.log");
    if let Ok(meta) = std::fs::metadata(&path) {
        if meta.len() > 1_048_576 {
            let old = path.with_extension("log.1");
            let _ = std::fs::remove_file(&old);
            let _ = std::fs::rename(&path, &old);
        }
    }
    if let Ok(mut f) = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)
    {
        use std::io::Write;
        let _ = f.write_all(line.as_bytes());
    }
}

/// 错误事件统一出口：弹窗由前端决定
fn notify_error_event(app: &tauri::AppHandle, message: &str) -> Result<(), String> {
    emit_to_main(
        app,
        "promptx-ai-error",
        serde_json::json!({ "message": message }),
    )
}

/// 前端诊断日志入口（与 Rust 日志写同一文件，便于对齐时间线）
#[tauri::command]
pub fn ai_debug_log(message: String) -> Result<(), String> {
    debug_log(&format!("[FE] {}", message));
    Ok(())
}

/// 优化截取结果错误类型
enum CaptureError {
    /// 未截取到新选区，但剪贴板有现有文本内容
    FallbackToClipboard {
        clipboard_text: String,
        foreground: Option<isize>,
    },
    /// 致命错误（如剪贴板亦为空、写剪贴板失败）
    Fatal(String),
}

/// 快捷键入口：截取选中文本并通知前端开始 AI 优化
/// 全程不显示主窗口，焦点始终停留在目标应用
pub async fn capture_selection_for_optimize(app: tauri::AppHandle) {
    // 检查与占位必须在同一次加锁内完成：capture_inner 含约 370ms 的等待，
    // 若先检查后登记，连按快捷键时两次触发都会通过检查，截取动作
    // （哨兵写入/模拟 Ctrl+C/读剪贴板）会交错执行、互相污染
    {
        let mut session = OPTIMIZE_SESSION.lock();
        let in_flight = session
            .as_ref()
            .map(|s| s.created_at.elapsed().as_millis() < SESSION_STALE_MS as u128)
            .unwrap_or(false);
        if in_flight {
            debug_log("已有优化进行中，忽略本次触发");
            return;
        }
        *session = Some(OptimizeSession {
            original_clipboard: None,
            selected_text: String::new(),
            created_at: std::time::Instant::now(),
            foreground: None,
        });
    }

    debug_log("快捷键触发: 开始截取选中文本");
    match capture_inner(&app).await {
        Ok((selected, original, foreground)) => {
            // 截取成功：把占位会话填充为真实内容（会话必然存在，除非超时被清）
            if let Some(session) = OPTIMIZE_SESSION.lock().as_mut() {
                session.original_clipboard = original;
                session.selected_text = selected.clone();
                session.foreground = foreground;
            }
            debug_log(&format!(
                "截取成功({} 字符)，通知前端调 AI",
                selected.chars().count()
            ));
            if let Err(e) = emit_to_main(
                &app,
                "promptx-ai-captured",
                serde_json::json!({ "text": selected }),
            ) {
                debug_log(&format!("前端事件发送失败: {}", e));
            }
        }
        Err(CaptureError::FallbackToClipboard {
            clipboard_text,
            foreground,
        }) => {
            // 未截取到新选区，但剪贴板有现有内容：
            // 将会话初始化为该剪贴板内容，以备用户在前端点击「使用剪贴板内容优化」
            if let Some(session) = OPTIMIZE_SESSION.lock().as_mut() {
                session.original_clipboard = Some(clipboard_text.clone());
                session.selected_text = clipboard_text.clone();
                session.foreground = foreground;
            }
            debug_log(&format!(
                "未截取到新选区，检测到剪贴板现有内容({} 字符)，发送 fallback 事件",
                clipboard_text.chars().count()
            ));
            if let Err(e) = emit_to_main(
                &app,
                "promptx-ai-fallback",
                serde_json::json!({
                    "clipboardText": clipboard_text,
                    "message": "未截取到选中文本，检测到剪贴板已有内容"
                }),
            ) {
                debug_log(&format!("前端 fallback 事件发送失败: {}", e));
            }
        }
        Err(CaptureError::Fatal(err)) => {
            // 截取失败：清除占位会话，弹出主窗口由前端展示错误
            *OPTIMIZE_SESSION.lock() = None;
            debug_log(&format!("截取失败: {}", err));
            match emit_to_main(
                &app,
                "promptx-ai-error",
                serde_json::json!({ "message": err }),
            ) {
                Ok(()) => debug_log("已通知前端展示错误"),
                Err(e) => debug_log(&format!("前端错误通知发送失败: {}", e)),
            }
        }
    }
}

/// 截断并转义内容用于日志预览
fn preview(s: &str, max: usize) -> String {
    let mut out: String = s.chars().take(max).collect::<String>().replace('\n', "\\n");
    if s.chars().count() > max {
        out.push('…');
    }
    out
}

async fn capture_inner(
    app: &tauri::AppHandle,
) -> Result<(String, Option<String>, Option<isize>), CaptureError> {
    // 0. 松开快捷键后稍作缓冲，确保用户物理修饰按键已全部抬起
    #[cfg(target_os = "windows")]
    {
        use windows::Win32::UI::Input::KeyboardAndMouse::{
            GetAsyncKeyState, VK_CONTROL, VK_LWIN, VK_MENU, VK_RWIN, VK_SHIFT,
        };
        let start = std::time::Instant::now();
        while start.elapsed() < Duration::from_millis(600) {
            unsafe {
                let alt_down = (GetAsyncKeyState(VK_MENU.0 as i32) as u16 & 0x8000) != 0;
                let ctrl_down = (GetAsyncKeyState(VK_CONTROL.0 as i32) as u16 & 0x8000) != 0;
                let shift_down = (GetAsyncKeyState(VK_SHIFT.0 as i32) as u16 & 0x8000) != 0;
                let win_down = (GetAsyncKeyState(VK_LWIN.0 as i32) as u16 & 0x8000) != 0
                    || (GetAsyncKeyState(VK_RWIN.0 as i32) as u16 & 0x8000) != 0;
                if !alt_down && !ctrl_down && !shift_down && !win_down {
                    break;
                }
            }
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
    }

    tokio::time::sleep(Duration::from_millis(50)).await;

    // 1. 记录当前前台窗口（贴回前恢复焦点用）
    let foreground = crate::utils::focus::foreground_window();
    if let Some(hwnd) = foreground {
        debug_log(&format!(
            "记录前台窗口: [{}]",
            crate::utils::focus::window_title(hwnd)
        ));
    }

    // 2. 保存原剪贴板内容，用于结束后恢复或重合判定
    let original = app.clipboard().read_text().ok();
    debug_log(&format!(
        "原剪贴板: {}",
        match &original {
            Some(t) => format!("{} 字符 [{}]", t.chars().count(), preview(t, 30)),
            None => "不可读".to_string(),
        }
    ));

    // 3. 先写入哨兵内容清空剪贴板：之后能读到非哨兵内容，当且仅当
    //    Ctrl+C 真的复制了新东西。
    suppress_capture_for(1_500);
    app.clipboard()
        .write_text(SENTINEL)
        .map_err(|e| CaptureError::Fatal(format!("无法写入剪贴板: {}", e)))?;

    tokio::time::sleep(Duration::from_millis(20)).await;

    // 4. 模拟 Ctrl+C 截取选中内容（窗口未显示，焦点仍在原应用）
    simulate_copy().map_err(|e| {
        debug_log(&format!("模拟 Ctrl+C 失败: {}", e));
        CaptureError::Fatal(format!("模拟按键失败: {}", e))
    })?;

    // 5. 轮询读取截取结果（最多 600ms，每 25ms 轮询一次），适应不同宿主应用的响应时间
    let mut selected = String::new();
    let poll_start = std::time::Instant::now();
    while poll_start.elapsed() < Duration::from_millis(600) {
        tokio::time::sleep(Duration::from_millis(25)).await;
        if let Ok(text) = app.clipboard().read_text() {
            if text != SENTINEL && !text.trim().is_empty() {
                selected = text;
                break;
            }
        }
    }

    // 6. 读取截取结果：仍为哨兵说明 Ctrl+C 没有产生新内容
    if selected.is_empty() {
        selected = app.clipboard().read_text().unwrap_or_default();
    }
    debug_log(&format!(
        "Ctrl+C 后剪贴板: {} 字符 [{}]",
        selected.chars().count(),
        preview(&selected, 30)
    ));

    if selected.trim().is_empty() || selected == SENTINEL {
        // 先把原剪贴板写回，保证系统剪贴板不残留哨兵字符
        if let Some(orig) = &original {
            let _ = app.clipboard().write_text(orig);
        }
        // 显式检查：如果原剪贴板中有有效内容（非空白且非哨兵），触发 fallback 候选
        if let Some(orig) = original {
            if !orig.trim().is_empty() && orig != SENTINEL {
                return Err(CaptureError::FallbackToClipboard {
                    clipboard_text: orig,
                    foreground,
                });
            }
        }
        return Err(CaptureError::Fatal(
            "未截取到选中文本，且剪贴板为空。请先在目标应用中选中要优化的内容".to_string(),
        ));
    }

    // 返回（选中文本, 原剪贴板, 前台窗口），会话由调用方登记
    Ok((selected, original, foreground))
}

/// 前端 AI 优化成功后调用：贴回原位置并保存历史
#[tauri::command]
pub async fn optimize_apply_result(app: tauri::AppHandle, text: String) -> Result<(), String> {
    debug_log(&format!("前端回调贴回: {} 字符", text.chars().count()));
    suppress_capture_for(1_500);

    app.clipboard()
        .write_text(&text)
        .map_err(|e| e.to_string())?;

    let session = OPTIMIZE_SESSION.lock().take();
    let (selected_text, foreground) = match &session {
        Some(s) => (s.selected_text.clone(), s.foreground),
        None => (String::new(), crate::utils::focus::foreground_window()),
    };

    if let Some(window) = app.get_webview_window("main") {
        if window.is_visible().unwrap_or(false) {
            window.hide().unwrap_or_default();
            tokio::time::sleep(Duration::from_millis(150)).await;
        }
    }
    // 贴回前把焦点恢复到截取时刻的前台窗口（AI 等待期间焦点可能漂移）
    if let Some(hwnd) = foreground {
        let current = crate::utils::focus::foreground_window();
        if current != Some(hwnd) {
            debug_log(&format!(
                "前台窗口已漂移: 当前 [{}]",
                crate::utils::focus::window_title(current.unwrap_or(0))
            ));
            let ok = crate::utils::focus::restore_focus(hwnd);
            debug_log(&format!("恢复焦点: {}", if ok { "成功" } else { "失败" }));
            tokio::time::sleep(Duration::from_millis(150)).await;
        }
    }
    debug_log(&format!(
        "贴回目标窗口: [{}]",
        crate::utils::focus::window_title(crate::utils::focus::foreground_window().unwrap_or(0))
    ));
    tokio::time::sleep(Duration::from_millis(PASTE_DELAY_MS)).await;
    let target_process = foreground_process_name();
    let use_ctrl_shift_v = should_use_ctrl_shift_v(target_process.as_deref());
    simulate_paste_with_mode(use_ctrl_shift_v).map_err(|e| {
        debug_log(&format!("模拟粘贴失败: {}", e));
        format!("模拟按键失败: {}", e)
    })?;
    debug_log("已模拟粘贴，优化结果已保留在剪贴板中");

    // 保存历史（失败不影响主流程）
    save_ai_history(&app, &selected_text, &text);
    Ok(())
}

/// 划词翻译记录的原前台窗口（用于译文「原位替换」）
static TRANSLATE_FOREGROUND: Mutex<Option<isize>> = Mutex::new(None);

/// 划词翻译快捷键入口：复用稳定选区截取链路，截取后立即还原原剪贴板，不污染剪贴板
pub async fn capture_selection_for_translate(app: tauri::AppHandle) {
    match capture_inner(&app).await {
        Ok((selected, original, foreground)) => {
            if let Some(orig) = original {
                suppress_capture_for(900);
                let _ = app.clipboard().write_text(&orig);
            }
            *TRANSLATE_FOREGROUND.lock() = foreground;
            let _ = crate::commands::window::show_main_window_internal(&app);
            let _ = emit_to_main(
                &app,
                "promptx-translate-captured",
                serde_json::json!({
                    "text": selected,
                    "canReplace": true,
                    "fromClipboard": false
                }),
            );
        }
        Err(CaptureError::FallbackToClipboard {
            clipboard_text,
            foreground,
        }) => {
            *TRANSLATE_FOREGROUND.lock() = foreground;
            let _ = crate::commands::window::show_main_window_internal(&app);
            let _ = emit_to_main(
                &app,
                "promptx-translate-captured",
                serde_json::json!({
                    "text": clipboard_text,
                    "canReplace": false,
                    "fromClipboard": true
                }),
            );
        }
        Err(CaptureError::Fatal(_)) => {
            *TRANSLATE_FOREGROUND.lock() = None;
            let _ = crate::commands::window::show_main_window_internal(&app);
            let _ = emit_to_main(
                &app,
                "promptx-translate-captured",
                serde_json::json!({
                    "text": "",
                    "canReplace": false,
                    "fromClipboard": false
                }),
            );
        }
    }
}

/// 译文卡片「原位替换」：写回剪贴板 → 隐藏主窗口 → 恢复原窗口焦点 → 模拟粘贴
#[tauri::command]
pub async fn translate_replace_selection(
    app: tauri::AppHandle,
    text: String,
) -> Result<(), String> {
    suppress_capture_for(1_500);
    app.clipboard()
        .write_text(&text)
        .map_err(|e| e.to_string())?;

    let foreground = TRANSLATE_FOREGROUND.lock().take();
    if let Some(window) = app.get_webview_window("main") {
        if window.is_visible().unwrap_or(false) {
            let _ = window.hide();
            tokio::time::sleep(Duration::from_millis(120)).await;
        }
    }
    if let Some(hwnd) = foreground {
        let current = crate::utils::focus::foreground_window();
        if current != Some(hwnd) {
            let _ = crate::utils::focus::restore_focus(hwnd);
            tokio::time::sleep(Duration::from_millis(120)).await;
        }
    }
    tokio::time::sleep(Duration::from_millis(PASTE_DELAY_MS)).await;
    let target_process = foreground_process_name();
    let use_ctrl_shift_v = should_use_ctrl_shift_v(target_process.as_deref());
    simulate_paste_with_mode(use_ctrl_shift_v).map_err(|e| format!("模拟按键失败: {}", e))?;
    Ok(())
}

/// 前端调用：为优化会话登记上下文（用于重新生成或 fallback 使用剪贴板时）
#[tauri::command]
pub fn prepare_optimize_session(
    text: String,
    original_clipboard: Option<String>,
) -> Result<(), String> {
    let foreground = crate::utils::focus::foreground_window();
    let mut session = OPTIMIZE_SESSION.lock();
    *session = Some(OptimizeSession {
        original_clipboard,
        selected_text: text,
        created_at: std::time::Instant::now(),
        foreground,
    });
    Ok(())
}

/// 前端在 fallback 弹窗中点击「重新获取选区」：隐藏主窗口并重新尝试截取
#[tauri::command]
pub async fn ai_retry_capture(app: tauri::AppHandle) -> Result<(), String> {
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.hide();
    }
    // 等待窗口隐藏并归还焦点
    tokio::time::sleep(Duration::from_millis(300)).await;
    capture_selection_for_optimize(app).await;
    Ok(())
}

/// 剪贴板模式快捷键入口：优化剪贴板内容并把结果写回剪贴板
/// 全程不模拟按键、不依赖目标应用焦点，适用于终端/自绘界面等选区不可靠的场景
pub async fn capture_clipboard_for_optimize(app: tauri::AppHandle) {
    // 查重与占位在同一临界区完成：快速连按时第二次触发直接被拒，
    // 不会出现两次都通过判定、双重发事件的情况
    {
        let mut in_flight = CLIPBOARD_IN_FLIGHT.lock();
        if let Some(t) = in_flight.as_ref() {
            if t.elapsed().as_millis() < SESSION_STALE_MS as u128 {
                debug_log("剪贴板优化进行中，忽略本次触发");
                return;
            }
        }
        *in_flight = Some(std::time::Instant::now());
    }

    debug_log("剪贴板优化触发: 读取剪贴板");
    let text = match app.clipboard().read_text() {
        Ok(t) => t,
        Err(e) => {
            let msg = format!("读取剪贴板失败: {}", e);
            debug_log(&msg);
            // 失败路径必须清除占位，否则后续触发要等到超时才能恢复
            *CLIPBOARD_IN_FLIGHT.lock() = None;
            let _ = notify_error_event(&app, &msg);
            return;
        }
    };
    if text.trim().is_empty() {
        let msg = "剪贴板为空，请先复制要优化的内容".to_string();
        debug_log(&msg);
        *CLIPBOARD_IN_FLIGHT.lock() = None;
        let _ = notify_error_event(&app, &msg);
        return;
    }

    *CLIPBOARD_ORIGINAL.lock() = Some(text.clone());
    debug_log(&format!(
        "剪贴板内容({} 字符) [{}]，通知前端调 AI",
        text.chars().count(),
        preview(&text, 30)
    ));
    let _ = emit_to_main(
        &app,
        "promptx-ai-clipboard",
        serde_json::json!({ "text": text }),
    );
}

/// 前端剪贴板优化成功后调用：结果写回剪贴板（用户自行粘贴）
#[tauri::command]
pub async fn clipboard_optimize_apply_result(
    app: tauri::AppHandle,
    text: String,
) -> Result<(), String> {
    debug_log(&format!(
        "剪贴板优化回调: 写回 {} 字符",
        text.chars().count()
    ));
    suppress_capture_for(1_200);
    app.clipboard()
        .write_text(&text)
        .map_err(|e| e.to_string())?;
    *CLIPBOARD_IN_FLIGHT.lock() = None;

    let original = CLIPBOARD_ORIGINAL.lock().take();
    if let Some(orig) = original.as_deref() {
        // 保存历史（失败不影响主流程）
        save_ai_history(&app, orig, &text);
    }
    debug_log("优化结果已写回剪贴板，可直接 Ctrl+V 粘贴");
    Ok(())
}

/// 前端剪贴板优化失败后调用：结束会话（原剪贴板未被修改，无需恢复）
#[tauri::command]
pub fn clipboard_optimize_cancel() -> Result<(), String> {
    debug_log("剪贴板优化取消");
    *CLIPBOARD_IN_FLIGHT.lock() = None;
    let _ = CLIPBOARD_ORIGINAL.lock().take();
    Ok(())
}

/// 前端 AI 优化失败后调用：恢复原剪贴板并结束会话
#[tauri::command]
pub fn optimize_cancel(app: tauri::AppHandle) -> Result<(), String> {
    debug_log("前端回调取消: 恢复原剪贴板");
    suppress_capture_for(900);
    if let Some(session) = OPTIMIZE_SESSION.lock().take() {
        if let Some(orig) = session.original_clipboard {
            let _ = app.clipboard().write_text(&orig);
        }
    }
    Ok(())
}

/// 超出上限时清理「AI 优化」空间中最旧的条目（不影响其他空间）；
/// import_data 导入后也调用，防止导入数据绕过历史上限
pub(crate) fn trim_ai_history(prompts: &mut Vec<Prompt>) {
    let mut idx: Vec<(chrono::DateTime<Utc>, usize)> = prompts
        .iter()
        .enumerate()
        .filter(|(_, p)| p.space_id == AI_HISTORY_SPACE_ID)
        .map(|(i, p)| (p.created_at, i))
        .collect();
    if idx.len() <= MAX_AI_HISTORY {
        return;
    }
    idx.sort_by_key(|(t, _)| *t);
    let remove: std::collections::HashSet<usize> = idx[..idx.len() - MAX_AI_HISTORY]
        .iter()
        .map(|(_, i)| *i)
        .collect();
    let mut keep = Vec::with_capacity(prompts.len() - remove.len());
    for (i, prompt) in prompts.drain(..).enumerate() {
        if !remove.contains(&i) {
            keep.push(prompt);
        }
    }
    *prompts = keep;
}

/// 保存优化结果到「AI 优化」历史空间（空间不存在则自动创建）
fn save_ai_history(app: &tauri::AppHandle, original: &str, optimized: &str) {
    if let Err(err) = (|| -> Result<(), String> {
        let state: State<AppState> = app.state();
        let storage = state.storage.write();
        let mut data = storage.load().map_err(|e| e.to_string())?;

        // 确保「AI 优化」空间存在
        if !data.spaces.iter().any(|s| s.id == AI_HISTORY_SPACE_ID) {
            let now = Utc::now();
            let max_order = data.spaces.iter().map(|s| s.order).max().unwrap_or(0);
            data.spaces.push(Space {
                id: AI_HISTORY_SPACE_ID.to_string(),
                name: "AI 优化".to_string(),
                icon: "✨".to_string(),
                color: "#8B5CF6".to_string(),
                order: max_order + 1,
                created_at: now,
                updated_at: now,
            });
        }

        let now = Utc::now();
        // 标题：原文压缩空白后取前 30 字符
        let flattened = original.split_whitespace().collect::<Vec<_>>().join(" ");
        let char_count = flattened.chars().count();
        let mut title: String = flattened.chars().take(30).collect();
        if char_count > 30 {
            title.push('…');
        }
        if title.is_empty() {
            title = "未命名优化".to_string();
        }

        data.prompts.push(Prompt {
            id: Uuid::new_v4().to_string(),
            title,
            content: optimized.to_string(),
            tags: vec!["AI优化".to_string()],
            space_id: AI_HISTORY_SPACE_ID.to_string(),
            variables: Vec::new(),
            usage_count: 0,
            last_used_at: None,
            created_at: now,
            updated_at: now,
            favorite: false,
            pinned: false,
        });

        // 条数超限时清理最旧条目
        trim_ai_history(&mut data.prompts);

        storage.save(data).map_err(|e| e.to_string())?;
        Ok(())
    })() {
        eprintln!("保存 AI 优化历史失败: {}", err);
    }
}

/// 向主窗口前端发送事件
fn emit_to_main(
    app: &tauri::AppHandle,
    event: &str,
    payload: serde_json::Value,
) -> Result<(), String> {
    let window = app
        .get_webview_window("main")
        .ok_or_else(|| "主窗口不存在".to_string())?;
    window.emit(event, payload).map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::AI_HISTORY_SPACE_ID;

    #[test]
    fn test_trim_ai_history_keeps_newest_200() {
        let base = Utc::now();
        let mut prompts: Vec<Prompt> = (0..202)
            .map(|i| Prompt {
                id: format!("ai_{}", i),
                title: format!("t{}", i),
                content: String::new(),
                tags: vec!["AI优化".to_string()],
                space_id: AI_HISTORY_SPACE_ID.to_string(),
                variables: Vec::new(),
                usage_count: 0,
                last_used_at: None,
                created_at: base - chrono::Duration::seconds(1000 - i as i64),
                updated_at: base,
                favorite: false,
                pinned: false,
            })
            .collect();
        // 其他空间的条目不受影响
        prompts.push(Prompt {
            id: "other".to_string(),
            title: "其他空间".to_string(),
            content: String::new(),
            tags: vec![],
            space_id: "space_work".to_string(),
            variables: Vec::new(),
            usage_count: 0,
            last_used_at: None,
            created_at: base - chrono::Duration::seconds(2000),
            updated_at: base,
            favorite: false,
            pinned: false,
        });

        trim_ai_history(&mut prompts);

        let ai: Vec<&Prompt> = prompts
            .iter()
            .filter(|p| p.space_id == AI_HISTORY_SPACE_ID)
            .collect();
        assert_eq!(ai.len(), MAX_AI_HISTORY);
        // 保留的是最新的（id 数字更大）
        assert!(
            prompts.iter().any(|p| p.id == "other"),
            "其他空间条目不应被清理"
        );
        assert!(!prompts.iter().any(|p| p.id == "ai_0"), "最旧条目应被清理");
    }

    #[test]
    fn test_title_truncation() {
        let flattened: String =
            "这是一段很长很长很长很长很长很长很长很长很长很长很长很长很长很长的选中文本"
                .split_whitespace()
                .collect::<Vec<_>>()
                .join(" ");
        let mut title: String = flattened.chars().take(30).collect();
        if flattened.chars().count() > 30 {
            title.push('…');
        }
        assert_eq!(title.chars().count(), 31);
        assert!(title.ends_with('…'));
    }
}
