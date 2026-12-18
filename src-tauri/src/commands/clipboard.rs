//! 剪贴板命令

use crate::services::clipboard_monitor::{
    is_monitor_paused, set_monitor_paused, suppress_capture_for,
};
use crate::services::ocr::ocr_clipboard_image;
use crate::services::paste_rules::{foreground_process_name, resolve_paste_behavior};
use crate::AppState;
use chrono::Utc;
use parking_lot::Mutex;
use std::time::Duration;
use tauri::{Emitter, Manager, State};
use tauri_plugin_clipboard_manager::ClipboardExt;

/// 全局保存唤醒时的剪贴板内容（在窗口显示前复制）
pub static WAKEUP_CLIPBOARD: Mutex<Option<String>> = Mutex::new(None);

/// 模拟粘贴后等待目标应用读取剪贴板的时长，之后才恢复原剪贴板。
/// 过短会导致慢速应用（IDE/终端/远程会话）粘到恢复后的旧内容。
/// ai.rs 的 AI 贴回链路与本文件共用同一取值
pub const RESTORE_DELAY_MS: u64 = 500;

/// 获取唤醒时保存的剪贴板内容（用于 {{clipboard}} 变量）
#[tauri::command]
pub fn get_wakeup_clipboard() -> Result<String, String> {
    let guard = WAKEUP_CLIPBOARD.lock();
    Ok(guard.clone().unwrap_or_default())
}

/// 唤醒时保存剪贴板内容（在窗口显示前调用）
/// 用户需要先手动 Ctrl+C 复制选中内容
pub fn capture_selection_on_wakeup(app: &tauri::AppHandle) {
    // 直接读取剪贴板内容（用户已手动复制）
    let clipboard_content = app.clipboard().read_text().ok();

    let mut guard = WAKEUP_CLIPBOARD.lock();
    *guard = clipboard_content;
}

/// 输出到剪贴板并模拟粘贴，之后按分应用规则恢复原剪贴板内容
#[tauri::command]
pub async fn paste_and_restore(
    app: tauri::AppHandle,
    state: State<'_, AppState>,
    text: String,
    #[allow(non_snake_case)] plainOnly: Option<bool>,
) -> Result<(), String> {
    suppress_capture_for(1_600);
    // 保存原始剪贴板内容
    let original = app.clipboard().read_text().ok();

    let rules = {
        let storage = state.storage.read();
        storage
            .load_arc()
            .map(|d| d.settings.app_paste_rules.clone())
            .unwrap_or_default()
    };

    let output_text = if plainOnly.unwrap_or(false) {
        text.replace("\r\n", "\n")
    } else {
        text
    };

    // 设置剪贴板内容
    app.clipboard()
        .write_text(&output_text)
        .map_err(|e| e.to_string())?;

    // 隐藏窗口
    if let Some(window) = app.get_webview_window("main") {
        window.hide().unwrap_or_default();
        crate::commands::window::on_main_hidden(&app);
    }

    // 等待窗口隐藏完成并归还焦点给目标应用
    tokio::time::sleep(Duration::from_millis(120)).await;

    // 焦点回到目标应用后再探测进程名，匹配分应用粘贴策略（如终端用 Ctrl+Shift+V）
    let target_process = foreground_process_name();
    let behavior = resolve_paste_behavior(target_process.as_deref(), &rules);

    if behavior.force_plain_text && !plainOnly.unwrap_or(false) {
        let plain = output_text.replace("\r\n", "\n");
        let _ = app.clipboard().write_text(&plain);
    }

    // 模拟粘贴
    simulate_paste_with_mode(behavior.use_ctrl_shift_v)
        .map_err(|e| format!("模拟按键失败: {}", e))?;

    // 等待粘贴完成后恢复原剪贴板（支持按规则自定义延迟）
    suppress_capture_for(behavior.delay_ms.saturating_add(600));
    tokio::time::sleep(Duration::from_millis(behavior.delay_ms)).await;
    if let Some(orig) = original {
        app.clipboard()
            .write_text(&orig)
            .map_err(|e| e.to_string())?;
    }

    Ok(())
}

/// 仅复制到剪贴板（不自动粘贴）；Ctrl+Enter 与工具箱快捷复制共用
#[tauri::command]
pub async fn copy_text_only(
    app: tauri::AppHandle,
    text: String,
    #[allow(non_snake_case)] hideAfter: Option<bool>,
) -> Result<(), String> {
    suppress_capture_for(1_000);
    app.clipboard()
        .write_text(&text)
        .map_err(|e| e.to_string())?;

    if hideAfter.unwrap_or(true) {
        if let Some(window) = app.get_webview_window("main") {
            window.hide().unwrap_or_default();
            crate::commands::window::on_main_hidden(&app);
        }
    }
    Ok(())
}

/// 读取轻量剪贴板历史列表
#[tauri::command]
pub async fn get_clipboard_history(
    state: State<'_, AppState>,
) -> Result<Vec<crate::models::ClipboardEntry>, String> {
    let storage = state.storage.read();
    let data = storage.load().map_err(|e| e.to_string())?;
    Ok(data.clipboard_history)
}

/// 置顶/取消置顶剪贴板条目
#[tauri::command]
pub async fn toggle_clipboard_pin(
    id: String,
    app: tauri::AppHandle,
    state: State<'_, AppState>,
) -> Result<Vec<crate::models::ClipboardEntry>, String> {
    let storage = state.storage.clone();
    let updated = tauri::async_runtime::spawn_blocking(move || {
        let storage = storage.write();
        let mut data = storage.load().map_err(|e| e.to_string())?;
        if let Some(entry) = data.clipboard_history.iter_mut().find(|e| e.id == id) {
            entry.pinned = !entry.pinned;
            entry.updated_at = Utc::now();
        }
        let res = data.clipboard_history.clone();
        storage.save(data).map_err(|e| e.to_string())?;
        Ok::<_, String>(res)
    })
    .await
    .map_err(|e| e.to_string())??;

    if let Some(win) = app.get_webview_window("main") {
        let _ = win.emit("clipboard-history-updated", serde_json::json!({}));
    }
    Ok(updated)
}

/// 删除单条剪贴板历史
#[tauri::command]
pub async fn delete_clipboard_entry(
    id: String,
    app: tauri::AppHandle,
    state: State<'_, AppState>,
) -> Result<Vec<crate::models::ClipboardEntry>, String> {
    let storage = state.storage.clone();
    let updated = tauri::async_runtime::spawn_blocking(move || {
        let storage = storage.write();
        let mut data = storage.load().map_err(|e| e.to_string())?;
        data.clipboard_history.retain(|e| e.id != id);
        let res = data.clipboard_history.clone();
        storage.save(data).map_err(|e| e.to_string())?;
        Ok::<_, String>(res)
    })
    .await
    .map_err(|e| e.to_string())??;

    if let Some(win) = app.get_webview_window("main") {
        let _ = win.emit("clipboard-history-updated", serde_json::json!({}));
    }
    Ok(updated)
}

/// 清空所有未置顶的剪贴板历史
#[tauri::command]
pub async fn clear_unpinned_clipboard(
    app: tauri::AppHandle,
    state: State<'_, AppState>,
) -> Result<Vec<crate::models::ClipboardEntry>, String> {
    let storage = state.storage.clone();
    let updated = tauri::async_runtime::spawn_blocking(move || {
        let storage = storage.write();
        let mut data = storage.load().map_err(|e| e.to_string())?;
        data.clipboard_history.retain(|e| e.pinned);
        let res = data.clipboard_history.clone();
        storage.save(data).map_err(|e| e.to_string())?;
        Ok::<_, String>(res)
    })
    .await
    .map_err(|e| e.to_string())??;

    if let Some(win) = app.get_webview_window("main") {
        let _ = win.emit("clipboard-history-updated", serde_json::json!({}));
    }
    Ok(updated)
}

/// 暂停或恢复后台剪贴板监听
#[tauri::command]
pub fn set_clipboard_monitor_paused(paused: bool) -> bool {
    set_monitor_paused(paused);
    is_monitor_paused()
}

/// 查询当前剪贴板监听是否暂停
#[tauri::command]
pub fn get_clipboard_monitor_paused() -> bool {
    is_monitor_paused()
}

/// 识别剪贴板图片中的文字（Windows WinRT 原生 OCR）
#[tauri::command]
pub async fn ocr_clipboard_image_cmd(app: tauri::AppHandle) -> Result<String, String> {
    ocr_clipboard_image(&app).await
}

/// 恢复指定剪贴板内容（用户点击前端「恢复原剪贴板」时调用）
#[tauri::command]
pub fn restore_clipboard(app: tauri::AppHandle, text: String) -> Result<(), String> {
    suppress_capture_for(900);
    app.clipboard().write_text(&text).map_err(|e| e.to_string())
}

#[cfg(target_os = "windows")]
fn send_input_key(vk: windows::Win32::UI::Input::KeyboardAndMouse::VIRTUAL_KEY, keyup: bool) {
    use windows::Win32::UI::Input::KeyboardAndMouse::{
        MapVirtualKeyW, SendInput, INPUT, INPUT_0, INPUT_KEYBOARD, KEYBDINPUT, KEYBD_EVENT_FLAGS,
        KEYEVENTF_KEYUP, MAPVK_VK_TO_VSC,
    };
    let scancode = unsafe { MapVirtualKeyW(vk.0 as u32, MAPVK_VK_TO_VSC) as u16 };
    let flags = if keyup {
        KEYEVENTF_KEYUP
    } else {
        KEYBD_EVENT_FLAGS(0)
    };
    let input = INPUT {
        r#type: INPUT_KEYBOARD,
        Anonymous: INPUT_0 {
            ki: KEYBDINPUT {
                wVk: vk,
                wScan: scancode,
                dwFlags: flags,
                time: 0,
                dwExtraInfo: 0,
            },
        },
    };
    unsafe {
        SendInput(&[input], std::mem::size_of::<INPUT>() as i32);
    }
}

#[cfg(target_os = "windows")]
fn simulate_ctrl_combo(key_vk: u8) -> Result<(), String> {
    use windows::Win32::UI::Input::KeyboardAndMouse::{
        GetAsyncKeyState, VIRTUAL_KEY, VK_CONTROL, VK_MENU, VK_SHIFT,
    };

    unsafe {
        // 检查当前物理修饰键状态
        let alt_down = (GetAsyncKeyState(VK_MENU.0 as i32) as u16 & 0x8000) != 0;
        let shift_down = (GetAsyncKeyState(VK_SHIFT.0 as i32) as u16 & 0x8000) != 0;

        // 1. 先按下 Ctrl（在任何 Alt 变动前按下 Ctrl，彻底防止 Windows 激活菜单栏 SC_KEYMENU）
        send_input_key(VK_CONTROL, false);
        std::thread::sleep(std::time::Duration::from_millis(20));

        // 如果物理 Alt / Shift 仍被按住，在 Ctrl 保护下抬起它们
        if alt_down {
            send_input_key(VK_MENU, true);
        }
        if shift_down {
            send_input_key(VK_SHIFT, true);
        }

        // 2. 按下并释放目标键（C 或 V）
        send_input_key(VIRTUAL_KEY(key_vk as u16), false);
        std::thread::sleep(std::time::Duration::from_millis(30));
        send_input_key(VIRTUAL_KEY(key_vk as u16), true);
        std::thread::sleep(std::time::Duration::from_millis(20));

        // 恢复之前被临时抬起的物理修饰键（避免用户物理按键状态错乱）
        if alt_down {
            send_input_key(VK_MENU, false);
        }
        if shift_down {
            send_input_key(VK_SHIFT, false);
        }

        // 3. 释放 Ctrl
        send_input_key(VK_CONTROL, true);
    }
    Ok(())
}

/// 模拟复制按键 (Ctrl+C / Cmd+C)
#[cfg(target_os = "windows")]
pub fn simulate_copy() -> Result<(), String> {
    simulate_ctrl_combo(b'C')
}

#[cfg(not(target_os = "windows"))]
pub fn simulate_copy() -> Result<(), String> {
    simulate_copy_or_cut('c')
}

#[cfg(not(target_os = "windows"))]
fn simulate_copy_or_cut(key: char) -> Result<(), String> {
    use enigo::{Direction, Enigo, Key, Keyboard, Settings};

    let mut enigo =
        Enigo::new(&Settings::default()).map_err(|e| format!("enigo 初始化失败: {}", e))?;

    #[cfg(target_os = "macos")]
    {
        // macOS: Cmd+C/X
        let _ = enigo.key(Key::Meta, Direction::Press);
        let _ = enigo.key(Key::Unicode(key), Direction::Click);
        let _ = enigo.key(Key::Meta, Direction::Release);
    }

    #[cfg(target_os = "linux")]
    {
        // Linux: Ctrl+C/X
        let _ = enigo.key(Key::Control, Direction::Press);
        let _ = enigo.key(Key::Unicode(key), Direction::Click);
        let _ = enigo.key(Key::Control, Direction::Release);
    }

    Ok(())
}

/// 模拟粘贴按键 (支持标准 Ctrl+V 与终端 Ctrl+Shift+V)
#[cfg(target_os = "windows")]
pub fn simulate_paste_with_mode(use_ctrl_shift_v: bool) -> Result<(), String> {
    if !use_ctrl_shift_v {
        return simulate_ctrl_combo(b'V');
    }
    use windows::Win32::UI::Input::KeyboardAndMouse::{
        GetAsyncKeyState, VIRTUAL_KEY, VK_CONTROL, VK_MENU, VK_SHIFT,
    };

    unsafe {
        let alt_down = (GetAsyncKeyState(VK_MENU.0 as i32) as u16 & 0x8000) != 0;
        let shift_down = (GetAsyncKeyState(VK_SHIFT.0 as i32) as u16 & 0x8000) != 0;

        send_input_key(VK_CONTROL, false);
        std::thread::sleep(std::time::Duration::from_millis(20));
        if alt_down {
            send_input_key(VK_MENU, true);
        }
        if !shift_down {
            send_input_key(VK_SHIFT, false);
            std::thread::sleep(std::time::Duration::from_millis(15));
        }

        send_input_key(VIRTUAL_KEY(b'V' as u16), false);
        std::thread::sleep(std::time::Duration::from_millis(30));
        send_input_key(VIRTUAL_KEY(b'V' as u16), true);
        std::thread::sleep(std::time::Duration::from_millis(20));

        if !shift_down {
            send_input_key(VK_SHIFT, true);
        }
        if alt_down {
            send_input_key(VK_MENU, false);
        }
        send_input_key(VK_CONTROL, true);
    }
    Ok(())
}

/// 模拟粘贴按键 (Ctrl+V / Cmd+V)
#[cfg(target_os = "windows")]
pub fn simulate_paste() -> Result<(), String> {
    simulate_ctrl_combo(b'V')
}

#[cfg(not(target_os = "windows"))]
pub fn simulate_paste_with_mode(_use_ctrl_shift_v: bool) -> Result<(), String> {
    simulate_paste()
}

#[cfg(not(target_os = "windows"))]
pub fn simulate_paste() -> Result<(), String> {
    use enigo::{Direction, Enigo, Key, Keyboard, Settings};

    let mut enigo =
        Enigo::new(&Settings::default()).map_err(|e| format!("enigo 初始化失败: {}", e))?;

    #[cfg(target_os = "macos")]
    {
        // macOS: Cmd+V
        let _ = enigo.key(Key::Meta, Direction::Press);
        let _ = enigo.key(Key::Unicode('v'), Direction::Click);
        let _ = enigo.key(Key::Meta, Direction::Release);
    }

    #[cfg(target_os = "linux")]
    {
        // Linux: Ctrl+V
        let _ = enigo.key(Key::Control, Direction::Press);
        let _ = enigo.key(Key::Unicode('v'), Direction::Click);
        let _ = enigo.key(Key::Control, Direction::Release);
    }

    Ok(())
}
