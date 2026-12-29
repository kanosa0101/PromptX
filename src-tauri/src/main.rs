//! PromptX 应用入口

// Windows 下隐藏控制台窗口
#![cfg_attr(target_os = "windows", windows_subsystem = "windows")]

mod commands;
mod models;
mod nm_host;
mod nm_registry;
mod services;
mod utils;

use commands::clipboard::capture_selection_on_wakeup;
use commands::window;
use parking_lot::{Mutex, RwLock};
use services::storage::StorageService;
use std::sync::Arc;
use tauri::{Emitter, Manager};
use tauri_plugin_autostart::ManagerExt;
use tauri_plugin_clipboard_manager::ClipboardExt;
use tauri_plugin_global_shortcut::{GlobalShortcutExt, ShortcutState};

/// 应用状态
pub struct AppState {
    pub storage: Arc<RwLock<StorageService>>,
}

/// 全局快捷键注册状态：(名称, 键, 是否成功)，供前端提示冲突
pub static HOTKEY_STATUS: Mutex<Vec<(String, String, bool)>> = Mutex::new(Vec::new());

fn main() {
    // Native Messaging host 模式：浏览器按注册清单拉起（--nm-host 参数）
    if std::env::args().any(|a| a == "--nm-host") {
        std::process::exit(nm_host::run());
    }

    tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            if let Some(window) = app.get_webview_window("main") {
                let state = app.state::<AppState>();
                window::restore_window_position(&window, &state);
                let _ = window.show();
                let _ = window.set_focus();
            }
        }))
        .plugin(tauri_plugin_global_shortcut::Builder::new().build())
        .plugin(tauri_plugin_clipboard_manager::init())
        .plugin(tauri_plugin_autostart::init(
            tauri_plugin_autostart::MacosLauncher::LaunchAgent,
            Some(vec!["--hidden"]),
        ))
        .plugin(tauri_plugin_updater::Builder::new().build())
        .plugin(tauri_plugin_process::init())
        .setup(|app| {
            let storage = Arc::new(RwLock::new(StorageService::new(app)));
            let storage_for_events = storage.clone();
            app.manage(AppState { storage });

            if let Some(window) = app.get_webview_window("main") {
                if !std::env::args().any(|a| a == "--hidden") {
                    let state = app.state::<AppState>();
                    window::restore_window_position(&window, &state);
                    let _ = window.show();
                    let _ = window.set_focus();
                }
                if std::env::var("PROMPTX_DEVTOOLS").is_ok()
                    || std::env::var("PROMPTX_DEBUG").is_ok()
                {
                    window.open_devtools();
                }
            }

            // 旧版本兼容：把 data.json 中的明文 API Key 迁移到系统钥匙串
            {
                let state = app.state::<AppState>();
                let storage = state.storage.write();
                if let Ok(mut data) = storage.load() {
                    if crate::services::secret::migrate_plaintext_key(
                        &mut data,
                        &crate::services::secret::keychain(),
                    ) {
                        eprintln!("已将明文 API Key 迁移到系统钥匙串");
                        let _ = storage.save(data);
                    }
                }
            }

            let app_handle = app.handle().clone();
            apply_shortcuts(&app_handle);

            // 监听窗口失去焦点事件：按 autoHide 设置决定是否隐藏
            if let Some(window) = app.get_webview_window("main") {
                let window_clone = window.clone();
                let app_for_events = app_handle.clone();
                window.on_window_event(move |event| {
                    if let tauri::WindowEvent::Focused(false) = event {
                        if !window_clone.is_visible().unwrap_or(false) {
                            return;
                        }
                        let auto_hide = storage_for_events
                            .read()
                            .load_arc()
                            .map(|d| d.settings.auto_hide)
                            .unwrap_or(true);
                        if auto_hide {
                            window_clone.hide().unwrap_or_default();
                            let app_bg = app_for_events.clone();
                            std::thread::spawn(move || {
                                window::save_position(&app_bg);
                            });
                        }
                    }
                });
            }

            // 启动后台轻量纯文本剪贴板监听器
            crate::services::clipboard_monitor::start_clipboard_monitor(app_handle.clone());

            let state = app_handle.state::<AppState>();
            let storage_read = state.storage.read();
            if let Ok(data) = storage_read.load() {
                window::apply_opacity(&app_handle, data.settings.window_opacity);
                if data.settings.launch_at_login {
                    let _ = app_handle.autolaunch().enable();
                } else {
                    let _ = app_handle.autolaunch().disable();
                }
            }

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            // 提示词管理
            commands::prompt::get_app_data,
            commands::prompt::create_prompt,
            commands::prompt::update_prompt,
            commands::prompt::delete_prompt,
            commands::prompt::update_prompt_usage,
            commands::prompt::import_data,
            // 空间管理
            commands::space::create_space,
            commands::space::update_space,
            commands::space::delete_space,
            commands::space::reorder_spaces,
            // 剪贴板 & 去 Markdown & 图片 Data URL
            commands::clipboard::get_wakeup_clipboard,
            commands::clipboard::paste_and_restore,
            commands::clipboard::clean_markdown_paste,
            commands::clipboard::copy_text_only,
            commands::clipboard::restore_clipboard,
            commands::clipboard::get_clipboard_history,
            commands::clipboard::toggle_clipboard_pin,
            commands::clipboard::delete_clipboard_entry,
            commands::clipboard::clear_unpinned_clipboard,
            commands::clipboard::set_clipboard_monitor_paused,
            commands::clipboard::get_clipboard_monitor_paused,
            commands::clipboard::ocr_clipboard_image_cmd,
            commands::clipboard::clipboard_image_to_data_url_cmd,
            // AI 优化 & 划词翻译原位替换
            commands::ai::optimize_apply_result,
            commands::ai::optimize_cancel,
            commands::ai::ai_debug_log,
            commands::ai::prepare_optimize_session,
            commands::ai::ai_retry_capture,
            commands::ai::clipboard_optimize_apply_result,
            commands::ai::clipboard_optimize_cancel,
            commands::ai::translate_replace_selection,
            // 拉框截图 OCR / 截图翻译 / 贴图 / 复制图片
            commands::screenshot::start_screenshot_capture,
            commands::screenshot::get_screenshot_session,
            commands::screenshot::cancel_screenshot_capture,
            commands::screenshot::finish_screenshot_selection,
            // 设置
            commands::settings::get_settings,
            commands::settings::update_settings,
            commands::settings::register_hotkey,
            commands::settings::get_hotkey_status,
            // 窗口 / 双栏 / 置顶对照贴纸
            commands::window::hide_window,
            commands::window::show_window,
            commands::window::open_devtools,
            commands::window::set_main_window_mode,
            commands::window::open_sticker_window,
            commands::window::get_sticker_payload,
            commands::window::close_sticker_window,
            // 浏览器扩展同步（Native Messaging）
            commands::nm::get_nm_status,
            commands::nm::set_nm_sync,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

/// 按当前设置注册 6 个核心全局快捷键（先注销已有注册）
pub fn apply_shortcuts(app: &tauri::AppHandle) {
    use commands::settings::parse_hotkey;

    let (
        global_hotkey,
        optimize_hotkey,
        clipboard_hotkey,
        translate_hotkey,
        ocr_hotkey,
        markdown_clean_hotkey,
    ) = {
        let state = app.state::<AppState>();
        let storage = state.storage.read();
        match storage.load() {
            Ok(data) => (
                data.settings.global_hotkey.clone(),
                data.settings.optimize_hotkey.clone(),
                data.settings.clipboard_optimize_hotkey.clone(),
                data.settings.translate_hotkey.clone(),
                data.settings.ocr_hotkey.clone(),
                data.settings.markdown_clean_hotkey.clone(),
            ),
            Err(_) => (
                "Alt+Space".to_string(),
                "Ctrl+Alt+O".to_string(),
                "Ctrl+Shift+B".to_string(),
                "Ctrl+Alt+T".to_string(),
                "Ctrl+Shift+Q".to_string(),
                "Ctrl+Shift+M".to_string(),
            ),
        }
    };

    let _ = app.global_shortcut().unregister_all();
    let mut status: Vec<(String, String, bool)> = Vec::new();

    // 1. 窗口呼出快捷键
    match parse_hotkey(&global_hotkey) {
        Ok(shortcut) => {
            let result = app
                .global_shortcut()
                .on_shortcut(shortcut, |app, _shortcut, event| {
                    if event.state == ShortcutState::Pressed {
                        toggle_window_with_clipboard_capture(app);
                    }
                });
            let ok = result.is_ok();
            status.push(("窗口呼出".to_string(), global_hotkey.clone(), ok));
        }
        Err(_) => status.push(("窗口呼出".to_string(), global_hotkey.clone(), false)),
    }

    // 2. AI 选区优化快捷键（松开触发）
    if let Ok(shortcut) = parse_hotkey(&optimize_hotkey) {
        let result = app
            .global_shortcut()
            .on_shortcut(shortcut, |app, _shortcut, event| {
                if event.state == ShortcutState::Released {
                    let app = app.clone();
                    tauri::async_runtime::spawn(async move {
                        commands::ai::capture_selection_for_optimize(app).await;
                    });
                }
            });
        status.push((
            "AI 优化".to_string(),
            optimize_hotkey.clone(),
            result.is_ok(),
        ));
    }

    // 3. AI 剪贴板优化快捷键（松开触发）
    if let Ok(shortcut) = parse_hotkey(&clipboard_hotkey) {
        let result = app
            .global_shortcut()
            .on_shortcut(shortcut, |app, _shortcut, event| {
                if event.state == ShortcutState::Released {
                    let app = app.clone();
                    tauri::async_runtime::spawn(async move {
                        commands::ai::capture_clipboard_for_optimize(app).await;
                    });
                }
            });
        status.push((
            "剪贴板优化".to_string(),
            clipboard_hotkey.clone(),
            result.is_ok(),
        ));
    }

    // 4. 划词翻译快捷键（松开触发，截取后还原剪贴板并弹出译文卡片）
    if let Ok(shortcut) = parse_hotkey(&translate_hotkey) {
        let result = app
            .global_shortcut()
            .on_shortcut(shortcut, |app, _shortcut, event| {
                if event.state == ShortcutState::Released {
                    let app = app.clone();
                    tauri::async_runtime::spawn(async move {
                        commands::ai::capture_selection_for_translate(app).await;
                    });
                }
            });
        status.push((
            "划词翻译".to_string(),
            translate_hotkey.clone(),
            result.is_ok(),
        ));
    }

    // 5. 拉框截图 OCR / 截图翻译快捷键
    if let Ok(shortcut) = parse_hotkey(&ocr_hotkey) {
        let result = app
            .global_shortcut()
            .on_shortcut(shortcut, |app, _shortcut, event| {
                if event.state == ShortcutState::Pressed {
                    let app = app.clone();
                    tauri::async_runtime::spawn(async move {
                        if let Err(err) =
                            commands::screenshot::start_screenshot_capture(app.clone()).await
                        {
                            let _ = window::show_main_window_internal(&app);
                            if let Some(win) = app.get_webview_window("main") {
                                let _ = win.emit(
                                    "promptx-screenshot-ocr-error",
                                    serde_json::json!({ "mode": "ocr", "error": err }),
                                );
                            }
                        }
                    });
                }
            });
        status.push(("拉框截图".to_string(), ocr_hotkey.clone(), result.is_ok()));
    }

    // 6. 一键去除剪贴板 Markdown 快捷键（纯本地毫秒级净化）
    if let Ok(shortcut) = parse_hotkey(&markdown_clean_hotkey) {
        let result = app
            .global_shortcut()
            .on_shortcut(shortcut, |app, _shortcut, event| {
                if event.state == ShortcutState::Released {
                    let text = app.clipboard().read_text().unwrap_or_default();
                    let _ = window::show_main_window_internal(app);
                    if let Some(win) = app.get_webview_window("main") {
                        let _ = win.emit(
                            "promptx-clean-markdown-hotkey",
                            serde_json::json!({ "text": text }),
                        );
                    }
                }
            });
        status.push((
            "去 Markdown".to_string(),
            markdown_clean_hotkey.clone(),
            result.is_ok(),
        ));
    }

    *HOTKEY_STATUS.lock() = status;
}

/// 切换窗口显示/隐藏（带剪贴板捕获）
pub fn toggle_window_with_clipboard_capture(app: &tauri::AppHandle) {
    if let Some(window) = app.get_webview_window("main") {
        if window.is_visible().unwrap_or(false) {
            window.hide().unwrap_or_default();
            let app_bg = app.clone();
            tauri::async_runtime::spawn_blocking(move || {
                window::save_position(&app_bg);
            });
        } else {
            capture_selection_on_wakeup(app);
            let state = app.state::<AppState>();
            window::restore_window_position(&window, &state);
            window.show().unwrap_or_default();
            window.set_focus().unwrap_or_default();
        }
    }
}
