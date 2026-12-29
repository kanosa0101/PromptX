//! 图片原生离线 OCR（Windows WinRT Windows.Media.Ocr）
//!
//! 零外部二进制 / 零模型体积：直接读取 RGBA 像素或剪贴板位图并调用系统语言包内置的 OcrEngine；
//! 逐行遍历 `result.Lines()` 保留真实段落换行，并清理 WinRT 在相邻中文字符之间插入的多余空格。

use tauri_plugin_clipboard_manager::ClipboardExt;

#[cfg(any(target_os = "windows", test))]
fn is_cjk_or_fullwidth(ch: char) -> bool {
    matches!(
        ch as u32,
        0x3000..=0x303F
            | 0x3040..=0x309F
            | 0x30A0..=0x30FF
            | 0x4E00..=0x9FFF
            | 0xFF00..=0xFFEF
    )
}

/// 清理单行 WinRT OCR 文本：移除相邻 CJK 字符/全角标点间的多余 ASCII 空格，保留英文单词空格
#[cfg(any(target_os = "windows", test))]
pub fn clean_cjk_ocr_spaces(line: &str) -> String {
    let chars: Vec<char> = line.trim().chars().collect();
    if chars.is_empty() {
        return String::new();
    }
    let mut out = String::with_capacity(line.len());
    for (i, &ch) in chars.iter().enumerate() {
        if ch == ' ' && i > 0 && i + 1 < chars.len() {
            let prev = chars[i - 1];
            let next = chars[i + 1];
            if is_cjk_or_fullwidth(prev) && is_cjk_or_fullwidth(next) {
                continue;
            }
        }
        out.push(ch);
    }
    out
}

/// 合并多行 OCR 文本，过滤空行并保留真实换行
#[cfg(any(target_os = "windows", test))]
pub fn clean_ocr_lines(lines: &[String]) -> String {
    lines
        .iter()
        .map(|l| clean_cjk_ocr_spaces(l))
        .filter(|l| !l.is_empty())
        .collect::<Vec<_>>()
        .join("\n")
}

/// 从系统剪贴板读取图片并执行本地离线 OCR，返回保留换行的识别文本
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

/// 从系统剪贴板读取图片并编码为 PNG data URL（供可选视觉大模型直译/识别）
pub async fn clipboard_image_to_png_data_url(app: &tauri::AppHandle) -> Result<String, String> {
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

    tauri::async_runtime::spawn_blocking(move || {
        crate::services::screenshot::encode_rgba_to_png_data_url(&rgba, width, height)
    })
    .await
    .map_err(|e| e.to_string())?
}

/// 直接对内存中的 RGBA 像素执行 Windows WinRT 离线 OCR
#[cfg(target_os = "windows")]
pub async fn recognize_rgba_pixels(
    rgba: Vec<u8>,
    width: u32,
    height: u32,
) -> Result<String, String> {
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
                "初始化系统 WinRT OCR 引擎失败（请在 Windows 设置安装对应语言包，或开启视觉大模型）: {}",
                e
            )
        })?;

        let op = engine
            .RecognizeAsync(&bitmap)
            .map_err(|e| format!("启动 OCR 识别失败: {}", e))?;
        let result = op.get().map_err(|e| format!("OCR 识别执行失败: {}", e))?;

        // 逐行读取以保留真实段落换行
        if let Ok(lines) = result.Lines() {
            let count = lines.Size().unwrap_or(0);
            if count > 0 {
                let mut raw_lines = Vec::with_capacity(count as usize);
                for i in 0..count {
                    if let Ok(line) = lines.GetAt(i) {
                        if let Ok(text) = line.Text() {
                            raw_lines.push(text.to_string_lossy());
                        }
                    }
                }
                let cleaned = clean_ocr_lines(&raw_lines);
                if !cleaned.is_empty() {
                    return Ok(cleaned);
                }
            }
        }

        let text = result
            .Text()
            .map_err(|e| format!("读取 OCR 结果失败: {}", e))?;
        Ok(clean_cjk_ocr_spaces(&text.to_string_lossy()))
    })
    .await
    .map_err(|e| e.to_string())?
}

#[cfg(not(target_os = "windows"))]
pub async fn recognize_rgba_pixels(
    _rgba: Vec<u8>,
    _width: u32,
    _height: u32,
) -> Result<String, String> {
    Err("当前系统暂不支持内置 WinRT 截图 OCR".to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cleans_extra_spaces_between_cjk_chars_only() {
        let lines = vec![
            "你 好 世 界 ， 这 是 测试".to_string(),
            "Hello world from Rust".to_string(),
            "使用 PromptX 进行 翻 译".to_string(),
            "   ".to_string(),
        ];
        assert_eq!(
            clean_ocr_lines(&lines),
            "你好世界，这是测试\nHello world from Rust\n使用 PromptX 进行翻译"
        );
    }
}
