//! 一键拉框截图 OCR / 截图翻译 / 置顶贴图 / 复制图片命令

use crate::commands::window;
use crate::services::clipboard_monitor::suppress_capture_for;
use crate::services::ocr::recognize_rgba_pixels;
use crate::services::screenshot::{
    capture_virtual_screen, crop_rgba, encode_rgba_to_png_data_url, SCREENSHOT_SESSION,
};
use crate::AppState;
use serde::Serialize;
use std::time::Duration;
use tauri::{AppHandle, Emitter, Manager, State, WebviewUrl, WebviewWindowBuilder};
use tauri_plugin_clipboard_manager::ClipboardExt;

const OVERLAY_LABEL: &str = "screenshot-overlay";

#[derive(Debug, Clone, Serialize)]
pub struct ScreenshotOverlayMeta {
    pub width: u32,
    pub height: u32,
    #[serde(rename = "dataUrl")]
    pub data_url: String,
}

/// 开始拉框截图：隐藏主窗口 → 冻结抓取虚拟桌面 → 弹出全屏遮罩窗口
#[tauri::command]
pub async fn start_screenshot_capture(app: AppHandle) -> Result<(), String> {
    if let Some(main_win) = app.get_webview_window("main") {
        if main_win.is_visible().unwrap_or(false) {
            let _ = main_win.hide();
            tokio::time::sleep(Duration::from_millis(80)).await;
        }
    }

    if let Some(old) = app.get_webview_window(OVERLAY_LABEL) {
        let _ = old.close();
    }

    let captured = tauri::async_runtime::spawn_blocking(capture_virtual_screen)
        .await
        .map_err(|e| e.to_string())??;

    let origin_x = captured.origin_x;
    let origin_y = captured.origin_y;
    let width = captured.width;
    let height = captured.height;

    *SCREENSHOT_SESSION.lock() = Some(captured);

    let overlay = WebviewWindowBuilder::new(
        &app,
        OVERLAY_LABEL,
        WebviewUrl::App("index.html?view=screenshot".into()),
    )
    .title("PromptX Screenshot")
    .decorations(false)
    .always_on_top(true)
    .skip_taskbar(true)
    .resizable(false)
    .visible(false)
    .build()
    .map_err(|e| format!("创建截图遮罩窗口失败: {}", e))?;

    let _ = overlay.set_position(tauri::Position::Physical(tauri::PhysicalPosition {
        x: origin_x,
        y: origin_y,
    }));
    let _ = overlay.set_size(tauri::Size::Physical(tauri::PhysicalSize { width, height }));
    let _ = overlay.show();
    let _ = overlay.set_focus();
    Ok(())
}

/// 遮罩窗口挂载后读取冻结桌面帧
#[tauri::command]
pub fn get_screenshot_session() -> Option<ScreenshotOverlayMeta> {
    let guard = SCREENSHOT_SESSION.lock();
    guard.as_ref().map(|s| ScreenshotOverlayMeta {
        width: s.width,
        height: s.height,
        data_url: s.png_data_url.clone(),
    })
}

/// 取消拉框截图并释放内存快照
#[tauri::command]
pub fn cancel_screenshot_capture(app: AppHandle) -> Result<(), String> {
    *SCREENSHOT_SESSION.lock() = None;
    if let Some(overlay) = app.get_webview_window(OVERLAY_LABEL) {
        let _ = overlay.close();
    }
    Ok(())
}

/// 完成框选并分发动作：translate / ocr / pin_image / copy_image
#[tauri::command]
pub async fn finish_screenshot_selection(
    app: AppHandle,
    state: State<'_, AppState>,
    action: String,
    x_ratio: f64,
    y_ratio: f64,
    w_ratio: f64,
    h_ratio: f64,
) -> Result<(), String> {
    if let Some(overlay) = app.get_webview_window(OVERLAY_LABEL) {
        let _ = overlay.close();
    }

    let session = SCREENSHOT_SESSION
        .lock()
        .take()
        .ok_or_else(|| "截图会话已过期".to_string())?;

    let x = (x_ratio.clamp(0.0, 1.0) * session.width as f64).round() as u32;
    let y = (y_ratio.clamp(0.0, 1.0) * session.height as f64).round() as u32;
    let w = (w_ratio.clamp(0.0, 1.0) * session.width as f64).round() as u32;
    let h = (h_ratio.clamp(0.0, 1.0) * session.height as f64).round() as u32;

    if w < 4 || h < 4 {
        return Ok(());
    }

    let full_w = session.width;
    let full_h = session.height;
    let clamped_w = w.min(full_w.saturating_sub(x));
    let clamped_h = h.min(full_h.saturating_sub(y));
    let cropped = tauri::async_runtime::spawn_blocking(move || {
        crop_rgba(&session.rgba, full_w, full_h, x, y, clamped_w, clamped_h)
    })
    .await
    .map_err(|e| e.to_string())??;

    if action == "copy_image" {
        suppress_capture_for(1_000);
        let img = tauri::image::Image::new_owned(cropped, clamped_w, clamped_h);
        app.clipboard()
            .write_image(&img)
            .map_err(|e| format!("复制截图失败: {}", e))?;
        return Ok(());
    }

    let data_url = tauri::async_runtime::spawn_blocking({
        let bytes = cropped.clone();
        move || encode_rgba_to_png_data_url(&bytes, clamped_w, clamped_h)
    })
    .await
    .map_err(|e| e.to_string())??;

    if action == "pin_image" {
        window::open_image_sticker_internal(&app, data_url, clamped_w, clamped_h)?;
        return Ok(());
    }

    let vision_enabled = state
        .storage
        .read()
        .load_arc()
        .map(|d| d.settings.vision_ocr_enabled)
        .unwrap_or(false);

    let mode = if action == "ocr" { "ocr" } else { "translate" };
    let _ = window::show_main_window_internal(&app);

    if vision_enabled {
        if let Some(main_win) = app.get_webview_window("main") {
            let _ = main_win.emit(
                "promptx-screenshot-vision",
                serde_json::json!({
                    "mode": mode,
                    "imageDataUrl": data_url,
                }),
            );
        }
        return Ok(());
    }

    let ocr_res = recognize_rgba_pixels(cropped, clamped_w, clamped_h).await;
    if let Some(main_win) = app.get_webview_window("main") {
        match ocr_res {
            Ok(text) => {
                let _ = main_win.emit(
                    "promptx-screenshot-ocr",
                    serde_json::json!({
                        "mode": mode,
                        "text": text,
                        "imageDataUrl": data_url,
                    }),
                );
            }
            Err(error) => {
                let _ = main_win.emit(
                    "promptx-screenshot-ocr-error",
                    serde_json::json!({
                        "mode": mode,
                        "error": error,
                        "imageDataUrl": data_url,
                    }),
                );
            }
        }
    }

    Ok(())
}
