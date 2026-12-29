//! 窗口、定位策略（记住位置 / 居中 / 跟随鼠标）、双栏尺寸与置顶对照贴纸命令

use crate::models::Position;
use crate::AppState;
use parking_lot::Mutex;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use tauri::{AppHandle, Manager, State, WebviewUrl, WebviewWindowBuilder};

/// 贴纸窗口共享内存注册表（避免超长文本或图片 data URL 经 URL query 传递截断）
static STICKER_REGISTRY: std::sync::LazyLock<Mutex<HashMap<String, StickerPayload>>> =
    std::sync::LazyLock::new(|| Mutex::new(HashMap::new()));

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StickerPayload {
    pub id: String,
    pub title: String,
    pub content: String,
    #[serde(rename = "imageDataUrl", skip_serializing_if = "Option::is_none")]
    pub image_data_url: Option<String>,
}

/// 应用窗口透明度（通过 CSS 控制 webview 透明度）
pub fn apply_opacity(app: &AppHandle, opacity: f32) {
    if let Some(window) = app.get_webview_window("main") {
        let css = format!("document.documentElement.style.opacity = '{}'", opacity);
        let _ = window.eval(&css);
    }
}

/// 显示并聚焦主窗口（供命令与后台快捷键共用）
pub fn show_main_window_internal(app: &AppHandle) -> Result<(), String> {
    let window = app.get_webview_window("main").ok_or("Window not found")?;
    let state = app.state::<AppState>();
    if !window.is_visible().unwrap_or(false) {
        restore_window_position(&window, state.inner());
    }
    window.show().map_err(|e| e.to_string())?;
    window.set_focus().map_err(|e| e.to_string())
}

/// 显示并聚焦主窗口（错误横幅等场景专用：与 toggle 不同，已可见时不会隐藏）
#[tauri::command]
pub fn show_window(app: AppHandle) -> Result<(), String> {
    show_main_window_internal(&app)
}

/// 动态切换主窗口单栏 / 双栏尺寸（Ctrl+\）
#[tauri::command]
pub fn set_main_window_mode(app: AppHandle, dual_pane: bool) -> Result<(), String> {
    let window = app.get_webview_window("main").ok_or("Window not found")?;
    let (w, h) = if dual_pane {
        (860.0_f64, 460.0_f64)
    } else {
        (600.0_f64, 420.0_f64)
    };
    window
        .set_size(tauri::Size::Logical(tauri::LogicalSize::new(w, h)))
        .map_err(|e| e.to_string())?;

    if let (Ok(pos), Ok(size), Ok(Some(mon))) = (
        window.outer_position(),
        window.outer_size(),
        window.current_monitor(),
    ) {
        let mp = mon.position();
        let ms = mon.size();
        let min_x = mp.x;
        let max_x = mp.x + ms.width as i32 - size.width as i32;
        let min_y = mp.y;
        let max_y = mp.y + ms.height as i32 - size.height as i32;
        let clamped_x = pos.x.clamp(min_x, max_x.max(min_x));
        let clamped_y = pos.y.clamp(min_y, max_y.max(min_y));
        if clamped_x != pos.x || clamped_y != pos.y {
            let _ = window.set_position(tauri::Position::Physical(tauri::PhysicalPosition {
                x: clamped_x,
                y: clamped_y,
            }));
        }
    }
    Ok(())
}

/// 依据设置中的 `popupPlacement` 恢复或定位主窗口（remember / center / cursor）
pub fn restore_window_position(window: &tauri::WebviewWindow, state: &AppState) {
    let (placement, saved_position) = state
        .storage
        .read()
        .load_arc()
        .map(|data| {
            (
                data.settings.popup_placement.clone(),
                data.settings.window_position.clone(),
            )
        })
        .unwrap_or_else(|_| ("remember".to_string(), None));

    match placement.as_str() {
        "center" => center_on_monitor(window),
        "cursor" => {
            if let Some((cx, cy)) = cursor_screen_pos() {
                position_near_point(window, cx + 12, cy + 12);
            } else {
                center_on_monitor(window);
            }
        }
        _ => {
            if let Some(pos) = saved_position {
                if monitor_containing(window, pos.x, pos.y).is_some() {
                    window
                        .set_position(tauri::Position::Physical(tauri::PhysicalPosition {
                            x: pos.x,
                            y: pos.y,
                        }))
                        .unwrap_or_default();
                    return;
                }
            }
            center_on_monitor(window);
        }
    }
}

#[cfg(target_os = "windows")]
fn cursor_screen_pos() -> Option<(i32, i32)> {
    use windows::Win32::Foundation::POINT;
    use windows::Win32::UI::WindowsAndMessaging::GetCursorPos;
    let mut pt = POINT::default();
    if unsafe { GetCursorPos(&mut pt) }.is_ok() {
        Some((pt.x, pt.y))
    } else {
        None
    }
}

#[cfg(not(target_os = "windows"))]
fn cursor_screen_pos() -> Option<(i32, i32)> {
    None
}

fn position_near_point(window: &tauri::WebviewWindow, target_x: i32, target_y: i32) {
    let mon = monitor_containing(window, target_x, target_y)
        .or_else(|| window.current_monitor().ok().flatten());
    if let Some(m) = mon {
        let mp = m.position();
        let ms = m.size();
        let ws = window.outer_size().unwrap_or(tauri::PhysicalSize {
            width: 600,
            height: 420,
        });
        let min_x = mp.x + 8;
        let max_x = mp.x + ms.width as i32 - ws.width as i32 - 8;
        let min_y = mp.y + 8;
        let max_y = mp.y + ms.height as i32 - ws.height as i32 - 8;
        let x = target_x.clamp(min_x, max_x.max(min_x));
        let y = target_y.clamp(min_y, max_y.max(min_y));
        window
            .set_position(tauri::Position::Physical(tauri::PhysicalPosition { x, y }))
            .unwrap_or_default();
    } else {
        center_on_monitor(window);
    }
}

/// 位置是否落在某个已连接显示器的范围内
fn monitor_containing(window: &tauri::WebviewWindow, x: i32, y: i32) -> Option<tauri::Monitor> {
    let Ok(monitors) = window.available_monitors() else {
        return None;
    };
    monitors.into_iter().find(|m| {
        let p = m.position();
        let s = m.size();
        x >= p.x && y >= p.y && x < p.x + s.width as i32 && y < p.y + s.height as i32
    })
}

/// 在当前显示器上居中（偏上 1/3，符合呼出式面板习惯）
fn center_on_monitor(window: &tauri::WebviewWindow) {
    use tauri::Position;
    if let Some(monitor) = window.current_monitor().ok().flatten() {
        let monitor_pos = monitor.position();
        let monitor_size = monitor.size();
        let window_size = window.outer_size().unwrap_or_default();

        let x = monitor_pos.x + ((monitor_size.width.saturating_sub(window_size.width)) / 2) as i32;
        let y =
            monitor_pos.y + ((monitor_size.height.saturating_sub(window_size.height)) / 3) as i32;

        window
            .set_position(Position::Physical(tauri::PhysicalPosition { x, y }))
            .unwrap_or_default();
    }
}

/// 隐藏窗口（先隐藏让用户无感，再后台保存位置）
#[tauri::command]
pub fn hide_window(app: AppHandle) -> Result<(), String> {
    let window = app.get_webview_window("main").ok_or("Window not found")?;
    window.hide().map_err(|e| e.to_string())?;
    let app_bg = app.clone();
    tauri::async_runtime::spawn_blocking(move || save_position(&app_bg));
    Ok(())
}

/// 打开开发者工具（调试用，支持前端 F12 呼出）
#[tauri::command]
pub fn open_devtools(app: AppHandle) -> Result<(), String> {
    if let Some(window) = app.get_webview_window("main") {
        window.open_devtools();
    }
    Ok(())
}

/// 保存当前窗口位置
pub fn save_position(app: &AppHandle) {
    use tauri::Manager;
    if let Some(window) = app.get_webview_window("main") {
        let state = app.state::<AppState>();
        save_window_position_inner(&window, &state);
    }
}

fn save_window_position_inner(window: &tauri::WebviewWindow, state: &State<'_, AppState>) {
    if let Ok(pos) = window.outer_position() {
        let storage = state.storage.write();
        if let Ok(mut data) = storage.load() {
            data.settings.window_position = Some(Position { x: pos.x, y: pos.y });
            storage.save(data).unwrap_or_default();
        }
    }
}

// ===== 桌面置顶对照贴纸（文本 / 截图图片） =====

fn build_sticker_window(
    app: &AppHandle,
    title: String,
    payload: StickerPayload,
    width: f64,
    height: f64,
) -> Result<String, String> {
    let sticker_id = payload.id.clone();
    let label = format!("sticker-{}", sticker_id);
    STICKER_REGISTRY.lock().insert(sticker_id.clone(), payload);

    let url = WebviewUrl::App(format!("index.html?view=sticker&id={}", sticker_id).into());
    let win = WebviewWindowBuilder::new(app, &label, url)
        .title(if title.is_empty() {
            "PromptX Sticker".to_string()
        } else {
            title
        })
        .inner_size(width, height)
        .min_inner_size(200.0, 140.0)
        .resizable(true)
        .decorations(false)
        .transparent(true)
        .always_on_top(true)
        .skip_taskbar(true)
        .build()
        .map_err(|e| format!("创建桌面贴纸窗口失败: {}", e))?;

    let _ = win.show();
    let _ = win.set_focus();
    Ok(sticker_id)
}

#[tauri::command]
pub fn open_sticker_window(
    app: AppHandle,
    title: String,
    content: String,
) -> Result<String, String> {
    let short_id = uuid::Uuid::new_v4().simple().to_string()[..10].to_string();
    build_sticker_window(
        &app,
        title.clone(),
        StickerPayload {
            id: short_id,
            title,
            content,
            image_data_url: None,
        },
        320.0,
        220.0,
    )
}

/// 打开截图图片置顶贴纸（按图片尺寸自适应初始窗口大小）
pub fn open_image_sticker_internal(
    app: &AppHandle,
    image_data_url: String,
    width: u32,
    height: u32,
) -> Result<String, String> {
    let short_id = uuid::Uuid::new_v4().simple().to_string()[..10].to_string();
    let win_w = (width as f64).clamp(220.0, 900.0);
    let win_h = ((height as f64) + 56.0).clamp(160.0, 680.0);
    build_sticker_window(
        app,
        "置顶截图".to_string(),
        StickerPayload {
            id: short_id,
            title: "置顶截图".to_string(),
            content: String::new(),
            image_data_url: Some(image_data_url),
        },
        win_w,
        win_h,
    )
}

#[tauri::command]
pub fn get_sticker_payload(id: String) -> Option<StickerPayload> {
    STICKER_REGISTRY.lock().get(&id).cloned()
}

#[tauri::command]
pub fn close_sticker_window(app: AppHandle, id: String) -> Result<(), String> {
    STICKER_REGISTRY.lock().remove(&id);
    let label = if id.starts_with("sticker-") {
        id
    } else {
        format!("sticker-{}", id)
    };
    if let Some(w) = app.get_webview_window(&label) {
        w.close().map_err(|e| e.to_string())?;
    }
    Ok(())
}
