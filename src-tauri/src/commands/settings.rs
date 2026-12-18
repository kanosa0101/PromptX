//! 设置命令

use crate::commands::window;
use crate::models::Settings;
use crate::AppState;
use parking_lot::Mutex;
use tauri::State;
use tauri_plugin_autostart::ManagerExt;
use tauri_plugin_global_shortcut::Code;
use tauri_plugin_global_shortcut::Modifiers;
use tauri_plugin_global_shortcut::{GlobalShortcutExt, Shortcut, ShortcutState};

/// 串行化设置更新（钥匙串写入 + data.json 保存），避免并发保存彼此覆盖或与钥匙串乱序
static SETTINGS_UPDATE_LOCK: Mutex<()> = Mutex::new(());

/// 解析快捷键字符串为 Shortcut 对象
/// 格式: "Alt+Space", "Ctrl+K", "Shift+F1" 等
pub fn parse_hotkey(hotkey: &str) -> Result<Shortcut, String> {
    let mut modifiers = Modifiers::empty();
    let mut code = None;

    for part in hotkey.split('+') {
        let part = part.trim();
        match part.to_lowercase().as_str() {
            "alt" => modifiers |= Modifiers::ALT,
            "ctrl" | "control" => modifiers |= Modifiers::CONTROL,
            "shift" => modifiers |= Modifiers::SHIFT,
            "cmd" | "meta" | "super" => modifiers |= Modifiers::SUPER,
            _ => {
                // 尝试解析为按键码
                code = Some(parse_key_code(part)?);
            }
        }
    }

    let code = code.ok_or_else(|| format!("快捷键缺少按键: {}", hotkey))?;

    if modifiers.is_empty() {
        return Err(format!(
            "快捷键至少需要一个修饰键 (Alt/Ctrl/Shift/Cmd): {}",
            hotkey
        ));
    }

    Ok(Shortcut::new(Some(modifiers), code))
}

/// 解析按键名称为 Code
fn parse_key_code(key: &str) -> Result<Code, String> {
    match key.to_lowercase().as_str() {
        "space" => Ok(Code::Space),
        "a" => Ok(Code::KeyA),
        "b" => Ok(Code::KeyB),
        "c" => Ok(Code::KeyC),
        "d" => Ok(Code::KeyD),
        "e" => Ok(Code::KeyE),
        "f" => Ok(Code::KeyF),
        "g" => Ok(Code::KeyG),
        "h" => Ok(Code::KeyH),
        "i" => Ok(Code::KeyI),
        "j" => Ok(Code::KeyJ),
        "k" => Ok(Code::KeyK),
        "l" => Ok(Code::KeyL),
        "m" => Ok(Code::KeyM),
        "n" => Ok(Code::KeyN),
        "o" => Ok(Code::KeyO),
        "p" => Ok(Code::KeyP),
        "q" => Ok(Code::KeyQ),
        "r" => Ok(Code::KeyR),
        "s" => Ok(Code::KeyS),
        "t" => Ok(Code::KeyT),
        "u" => Ok(Code::KeyU),
        "v" => Ok(Code::KeyV),
        "w" => Ok(Code::KeyW),
        "x" => Ok(Code::KeyX),
        "y" => Ok(Code::KeyY),
        "z" => Ok(Code::KeyZ),
        "0" => Ok(Code::Digit0),
        "1" => Ok(Code::Digit1),
        "2" => Ok(Code::Digit2),
        "3" => Ok(Code::Digit3),
        "4" => Ok(Code::Digit4),
        "5" => Ok(Code::Digit5),
        "6" => Ok(Code::Digit6),
        "7" => Ok(Code::Digit7),
        "8" => Ok(Code::Digit8),
        "9" => Ok(Code::Digit9),
        "f1" => Ok(Code::F1),
        "f2" => Ok(Code::F2),
        "f3" => Ok(Code::F3),
        "f4" => Ok(Code::F4),
        "f5" => Ok(Code::F5),
        "f6" => Ok(Code::F6),
        "f7" => Ok(Code::F7),
        "f8" => Ok(Code::F8),
        "f9" => Ok(Code::F9),
        "f10" => Ok(Code::F10),
        "f11" => Ok(Code::F11),
        "f12" => Ok(Code::F12),
        "tab" => Ok(Code::Tab),
        "enter" | "return" => Ok(Code::Enter),
        "escape" | "esc" => Ok(Code::Escape),
        "backspace" => Ok(Code::Backspace),
        "delete" => Ok(Code::Delete),
        "insert" => Ok(Code::Insert),
        "home" => Ok(Code::Home),
        "end" => Ok(Code::End),
        "pageup" => Ok(Code::PageUp),
        "pagedown" => Ok(Code::PageDown),
        "arrowup" | "up" => Ok(Code::ArrowUp),
        "arrowdown" | "down" => Ok(Code::ArrowDown),
        "arrowleft" | "left" => Ok(Code::ArrowLeft),
        "arrowright" | "right" => Ok(Code::ArrowRight),
        _ => Err(format!("不支持的按键: {}", key)),
    }
}

/// 获取设置（API Key 从系统钥匙串附加，data.json 中不落明文）
#[tauri::command]
pub async fn get_settings(state: State<'_, AppState>) -> Result<Settings, String> {
    // 先拷贝出设置并释放读锁；钥匙串读取（域环境可达秒级）放阻塞池，
    // 既不持锁也不占用 tokio async worker
    let settings = {
        let storage = state.storage.read();
        storage.load().map_err(|e| e.to_string())?.settings
    };
    tauri::async_runtime::spawn_blocking(move || {
        crate::services::secret::attach_all_secrets(settings)
    })
    .await
    .map_err(|e| e.to_string())
}

/// 保留由后端独立维护的设置字段，防止前端整体替换设置时用旧快照覆盖磁盘上的最新值
fn merge_backend_managed_fields(mut incoming: Settings, existing: &Settings) -> Settings {
    incoming.window_position = existing.window_position.clone();
    incoming.nm_enabled = existing.nm_enabled;
    incoming.extension_id = existing.extension_id.clone();
    if incoming.webdav.last_sync_at.is_none() {
        incoming.webdav.last_sync_at = existing.webdav.last_sync_at.clone();
    }
    if incoming.webdav.last_sync_status.is_none() {
        incoming.webdav.last_sync_status = existing.webdav.last_sync_status.clone();
    }
    incoming
}

/// 更新设置（敏感凭据剥离到系统钥匙串后持久化；钥匙串不可用时回退明文）
#[tauri::command]
pub async fn update_settings(
    settings: Settings,
    app: tauri::AppHandle,
    state: State<'_, AppState>,
) -> Result<Settings, String> {
    // 钥匙串写入 + 全量保存（含双 fsync）都在阻塞池串行执行
    let storage = state.storage.clone();
    let (old_settings, persisted, view) = tauri::async_runtime::spawn_blocking(move || {
        let _update_guard = SETTINGS_UPDATE_LOCK.lock();
        let stashed = crate::services::secret::stash_all_secrets(settings);

        // 写锁作用域：必须在 apply_shortcuts 之前释放（其内部要拿读锁）
        let (old_settings, persisted) = {
            let storage = storage.write();
            let mut data = storage.load().map_err(|e| e.to_string())?;
            let old = data.settings.clone();
            let next = merge_backend_managed_fields(stashed, &old);

            data.settings = next.clone();
            storage.save(data).map_err(|e| e.to_string())?;
            (old, next)
        };

        // 返回给前端的是带真实凭据的视图（与 get_settings 一致）
        let view = crate::services::secret::attach_all_secrets(persisted.clone());
        Ok::<_, String>((old_settings, persisted, view))
    })
    .await
    .map_err(|e| e.to_string())??;

    // 仅在对应设置实际变化时才刷新透明度 / 自启动注册 / 全局快捷键
    if (old_settings.window_opacity - persisted.window_opacity).abs() > f32::EPSILON {
        window::apply_opacity(&app, persisted.window_opacity);
    }

    if old_settings.launch_at_login != persisted.launch_at_login {
        if persisted.launch_at_login {
            let _ = app.autolaunch().enable();
        } else {
            let _ = app.autolaunch().disable();
        }
    }

    let hotkeys_changed = old_settings.global_hotkey != persisted.global_hotkey
        || old_settings.optimize_hotkey != persisted.optimize_hotkey
        || old_settings.clipboard_optimize_hotkey != persisted.clipboard_optimize_hotkey
        || old_settings.toolbox_hotkey != persisted.toolbox_hotkey
        || old_settings.ocr_hotkey != persisted.ocr_hotkey
        || old_settings.paste_queue_hotkey != persisted.paste_queue_hotkey;
    let any_hotkey_failed = crate::HOTKEY_STATUS.lock().iter().any(|(_, _, ok)| !*ok);
    if hotkeys_changed || any_hotkey_failed {
        crate::apply_shortcuts(&app);
    }

    if old_settings.capsule_enabled != persisted.capsule_enabled {
        window::sync_capsule_visibility(&app);
    }

    Ok(view)
}

/// 快捷键注册状态（供前端提示冲突）
#[derive(serde::Serialize)]
pub struct HotkeyStatus {
    pub name: String,
    pub hotkey: String,
    pub ok: bool,
}

/// 查询全局快捷键注册状态（启动时与保存设置后由前端调用）
#[tauri::command]
pub fn get_hotkey_status() -> Result<Vec<HotkeyStatus>, String> {
    let guard = crate::HOTKEY_STATUS.lock();
    Ok(guard
        .iter()
        .map(|(name, hotkey, ok)| HotkeyStatus {
            name: name.clone(),
            hotkey: hotkey.clone(),
            ok: *ok,
        })
        .collect())
}

/// 注册全局快捷键
#[tauri::command]
pub fn register_hotkey(
    app: tauri::AppHandle,
    hotkey: String,
    state: State<'_, AppState>,
) -> Result<(), String> {
    let new_shortcut = parse_hotkey(&hotkey)?;

    // 先注销旧快捷键
    let storage = state.storage.read();
    let data = storage.load().map_err(|e| e.to_string())?;
    let old_hotkey = &data.settings.global_hotkey;
    if let Ok(old_shortcut) = parse_hotkey(old_hotkey) {
        let _ = app.global_shortcut().unregister(old_shortcut);
    }
    drop(storage); // 释放读锁

    // 注册新快捷键
    app.global_shortcut()
        .on_shortcut(new_shortcut, |app, _shortcut, event| {
            if event.state == ShortcutState::Pressed {
                crate::toggle_window_with_clipboard_capture(app);
            }
        })
        .map_err(|e| format!("注册快捷键失败: {}", e))?;

    {
        let mut guard = crate::HOTKEY_STATUS.lock();
        if let Some(entry) = guard.iter_mut().find(|(name, _, _)| name == "窗口呼出") {
            entry.1 = hotkey;
            entry.2 = true;
        }
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_merge_backend_managed_fields_preserves_disk_state() {
        let existing = Settings {
            window_position: Some(crate::models::Position { x: 120, y: 240 }),
            nm_enabled: true,
            extension_id: "abcdefghijklmnopqrstuvwxyzabcdef".to_string(),
            ..Settings::default()
        };
        let incoming = Settings {
            theme: "dark".to_string(),
            window_position: None,
            nm_enabled: false,
            extension_id: String::new(),
            ..Settings::default()
        };

        let merged = merge_backend_managed_fields(incoming, &existing);
        assert_eq!(merged.theme, "dark");
        let pos = merged.window_position.unwrap();
        assert_eq!((pos.x, pos.y), (120, 240));
        assert!(merged.nm_enabled);
        assert_eq!(merged.extension_id, "abcdefghijklmnopqrstuvwxyzabcdef");
    }

    #[test]
    fn test_parse_hotkey_alt_space() {
        let shortcut = parse_hotkey("Alt+Space").unwrap();
        assert_eq!(shortcut.key, Code::Space);
        assert!(shortcut.mods.contains(Modifiers::ALT));
    }

    #[test]
    fn test_parse_hotkey_ctrl_k() {
        let shortcut = parse_hotkey("Ctrl+K").unwrap();
        assert_eq!(shortcut.key, Code::KeyK);
        assert!(shortcut.mods.contains(Modifiers::CONTROL));
    }

    #[test]
    fn test_parse_hotkey_shift_f1() {
        let shortcut = parse_hotkey("Shift+F1").unwrap();
        assert_eq!(shortcut.key, Code::F1);
        assert!(shortcut.mods.contains(Modifiers::SHIFT));
    }

    #[test]
    fn test_parse_hotkey_no_modifier() {
        let result = parse_hotkey("A");
        assert!(result.is_err());
    }

    #[test]
    fn test_parse_hotkey_unknown_key() {
        let result = parse_hotkey("Ctrl+UnknownKey");
        assert!(result.is_err());
    }

    #[test]
    fn test_parse_hotkey_multiple_modifiers() {
        let shortcut = parse_hotkey("Ctrl+Shift+S").unwrap();
        assert_eq!(shortcut.key, Code::KeyS);
        assert!(shortcut.mods.contains(Modifiers::CONTROL));
        assert!(shortcut.mods.contains(Modifiers::SHIFT));
    }
}
