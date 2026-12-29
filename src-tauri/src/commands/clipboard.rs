//! 剪贴板命令（含内置静默终端粘贴检测、图片 OCR/DataURL 与去 Markdown 写回粘贴）

use crate::services::clipboard_monitor::{
    is_monitor_paused, set_monitor_paused, suppress_capture_for,
};
use crate::services::ocr::{clipboard_image_to_png_data_url, ocr_clipboard_image};
use crate::services::paste_rules::{foreground_process_name, should_use_ctrl_shift_v};
use crate::AppState;
use chrono::Utc;
use parking_lot::Mutex;
use std::time::Duration;
use tauri::{Emitter, Manager, State};
use tauri_plugin_clipboard_manager::ClipboardExt;

/// 全局保存唤醒时的剪贴板内容（在窗口显示前复制）
pub static WAKEUP_CLIPBOARD: Mutex<Option<String>> = Mutex::new(None);

/// 模拟粘贴后等待目标应用读取剪贴板的时长，之后才恢复原剪贴板
pub const RESTORE_DELAY_MS: u64 = 500;

/// 获取唤醒时保存的剪贴板内容（用于 {{clipboard}} 变量）
#[tauri::command]
pub fn get_wakeup_clipboard() -> Result<String, String> {
    let guard = WAKEUP_CLIPBOARD.lock();
    Ok(guard.clone().unwrap_or_default())
}

/// 唤醒时保存剪贴板内容（在窗口显示前调用）
pub fn capture_selection_on_wakeup(app: &tauri::AppHandle) {
    let clipboard_content = app.clipboard().read_text().ok();
    let mut guard = WAKEUP_CLIPBOARD.lock();
    *guard = clipboard_content;
}

/// 输出到剪贴板并模拟粘贴（终端静默自动切 Ctrl+Shift+V），之后恢复原剪贴板
#[tauri::command]
pub async fn paste_and_restore(
    app: tauri::AppHandle,
    text: String,
    plain_only: Option<bool>,
) -> Result<(), String> {
    suppress_capture_for(1_600);
    let original = app.clipboard().read_text().ok();

    let output_text = if plain_only.unwrap_or(false) {
        text.replace("\r\n", "\n")
    } else {
        text
    };

    app.clipboard()
        .write_text(&output_text)
        .map_err(|e| e.to_string())?;

    if let Some(window) = app.get_webview_window("main") {
        window.hide().unwrap_or_default();
    }

    tokio::time::sleep(Duration::from_millis(120)).await;

    let target_process = foreground_process_name();
    let use_ctrl_shift_v = should_use_ctrl_shift_v(target_process.as_deref());

    simulate_paste_with_mode(use_ctrl_shift_v).map_err(|e| format!("模拟按键失败: {}", e))?;

    suppress_capture_for(RESTORE_DELAY_MS.saturating_add(600));
    tokio::time::sleep(Duration::from_millis(RESTORE_DELAY_MS)).await;
    if let Some(orig) = original {
        app.clipboard()
            .write_text(&orig)
            .map_err(|e| e.to_string())?;
    }

    Ok(())
}

/// 将净化后的纯文本写入剪贴板（可选同时模拟粘贴，不恢复脏 Markdown）
#[tauri::command]
pub async fn clean_markdown_paste(
    app: tauri::AppHandle,
    text: String,
    paste_now: Option<bool>,
) -> Result<(), String> {
    suppress_capture_for(1_400);
    app.clipboard()
        .write_text(&text)
        .map_err(|e| e.to_string())?;

    if paste_now.unwrap_or(false) {
        if let Some(window) = app.get_webview_window("main") {
            if window.is_visible().unwrap_or(false) {
                window.hide().unwrap_or_default();
                tokio::time::sleep(Duration::from_millis(120)).await;
            }
        }
        let target_process = foreground_process_name();
        let use_ctrl_shift_v = should_use_ctrl_shift_v(target_process.as_deref());
        simulate_paste_with_mode(use_ctrl_shift_v).map_err(|e| format!("模拟按键失败: {}", e))?;
    }

    Ok(())
}

/// 仅复制到剪贴板（不自动粘贴）
#[tauri::command]
pub async fn copy_text_only(
    app: tauri::AppHandle,
    text: String,
    hide_after: Option<bool>,
) -> Result<(), String> {
    suppress_capture_for(1_000);
    app.clipboard()
        .write_text(&text)
        .map_err(|e| e.to_string())?;

    if hide_after.unwrap_or(true) {
        if let Some(window) = app.get_webview_window("main") {
            window.hide().unwrap_or_default();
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

/// 将剪贴板图片转为 PNG Data URL（供可选视觉大模型直译/识别）
#[tauri::command]
pub async fn clipboard_image_to_data_url_cmd(app: tauri::AppHandle) -> Result<String, String> {
    clipboard_image_to_png_data_url(&app).await
}

/// 恢复指定剪贴板内容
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
        let alt_down = (GetAsyncKeyState(VK_MENU.0 as i32) as u16 & 0x8000) != 0;
        let shift_down = (GetAsyncKeyState(VK_SHIFT.0 as i32) as u16 & 0x8000) != 0;

        send_input_key(VK_CONTROL, false);
        std::thread::sleep(std::time::Duration::from_millis(20));

        if alt_down {
            send_input_key(VK_MENU, true);
        }
        if shift_down {
            send_input_key(VK_SHIFT, true);
        }

        send_input_key(VIRTUAL_KEY(key_vk as u16), false);
        std::thread::sleep(std::time::Duration::from_millis(30));
        send_input_key(VIRTUAL_KEY(key_vk as u16), true);
        std::thread::sleep(std::time::Duration::from_millis(20));

        if alt_down {
            send_input_key(VK_MENU, false);
        }
        if shift_down {
            send_input_key(VK_SHIFT, false);
        }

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
        let _ = enigo.key(Key::Meta, Direction::Press);
        let _ = enigo.key(Key::Unicode(key), Direction::Click);
        let _ = enigo.key(Key::Meta, Direction::Release);
    }

    #[cfg(target_os = "linux")]
    {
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
        let _ = enigo.key(Key::Meta, Direction::Press);
        let _ = enigo.key(Key::Unicode('v'), Direction::Click);
        let _ = enigo.key(Key::Meta, Direction::Release);
    }

    #[cfg(target_os = "linux")]
    {
        let _ = enigo.key(Key::Control, Direction::Press);
        let _ = enigo.key(Key::Unicode('v'), Direction::Click);
        let _ = enigo.key(Key::Control, Direction::Release);
    }

    Ok(())
}
