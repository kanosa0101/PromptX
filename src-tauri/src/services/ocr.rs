//! 剪贴板图片原生离线 OCR（Windows WinRT Windows.Media.Ocr）
//!
//! 零外部二进制 / 零模型体积：直接读取剪贴板位图并调用系统语言包内置的 OcrEngine。

use tauri_plugin_clipboard_manager::ClipboardExt;

/// 从系统剪贴板读取图片并执行本地离线 OCR，返回识别出的换行文本
pub async fn ocr_clipboard_image(app: &tauri::AppHandle) -> Result<String, String> {
    let image = app
        .clipboard()
        .read_image()
        .map_err(|_| "剪贴板中没有图片，请先截图或复制图片".to_string())?;

    let width = image.width();
    let height = image.height();
    let rgba = image.rgba().to_vec();

    if width == 0 || height == 0 || rgba.len() != (width as usize) * (height as usize) * 4 {
        return Err("剪贴板图片尺寸或像素格式无效".to_string());
    }

    recognize_rgba_pixels(rgba, width, height).await
}

#[cfg(target_os = "windows")]
async fn recognize_rgba_pixels(rgba: Vec<u8>, width: u32, height: u32) -> Result<String, String> {
    tauri::async_runtime::spawn_blocking(move || {
        use windows::Graphics::Imaging::{BitmapAlphaMode, BitmapPixelFormat, SoftwareBitmap};
        use windows::Media::Ocr::OcrEngine;
        use windows::Security::Cryptography::CryptographicBuffer;

        let mut bgra = Vec::with_capacity(rgba.len());
        for px in rgba.chunks_exact(4) {
            bgra.push(px[2]);
            bgra.push(px[1]);
            bgra.push(px[0]);
            bgra.push(px[3]);
        }

        let buffer = CryptographicBuffer::CreateFromByteArray(&bgra)
            .map_err(|e| format!("构造 WinRT 图像缓冲失败: {}", e))?;
        let raw_bmp = SoftwareBitmap::CreateCopyFromBuffer(
            &buffer,
            BitmapPixelFormat::Bgra8,
            width as i32,
            height as i32,
        )
        .map_err(|e| format!("创建 SoftwareBitmap 失败: {}", e))?;

        let bitmap = SoftwareBitmap::ConvertWithAlpha(
            &raw_bmp,
            BitmapPixelFormat::Bgra8,
            BitmapAlphaMode::Premultiplied,
        )
        .map_err(|e| format!("转换 Premultiplied Alpha 失败: {}", e))?;

        let engine = OcrEngine::TryCreateFromUserProfileLanguages().map_err(|e| {
            format!(
                "初始化系统 WinRT OCR 引擎失败（请确认系统已安装语言包）: {}",
                e
            )
        })?;

        let op = engine
            .RecognizeAsync(&bitmap)
            .map_err(|e| format!("启动 OCR 识别失败: {}", e))?;
        let result = op.get().map_err(|e| format!("OCR 识别执行失败: {}", e))?;
        let text = result
            .Text()
            .map_err(|e| format!("读取 OCR 结果失败: {}", e))?;
        Ok(text.to_string_lossy().trim().to_string())
    })
    .await
    .map_err(|e| e.to_string())?
}

#[cfg(not(target_os = "windows"))]
async fn recognize_rgba_pixels(
    _rgba: Vec<u8>,
    _width: u32,
    _height: u32,
) -> Result<String, String> {
    Err("当前系统暂不支持内置 WinRT 截图 OCR".to_string())
}
