//! 虚拟桌面屏幕捕获、RGBA 区域裁剪与 PNG 编码（零外部截图依赖）

use base64::engine::general_purpose::STANDARD as BASE64_STANDARD;
use base64::Engine;
use parking_lot::Mutex;

/// 冻结的屏幕快照（仅在拉框期间驻留内存，结束或取消即刻释放）
pub struct CapturedScreen {
    pub origin_x: i32,
    pub origin_y: i32,
    pub width: u32,
    pub height: u32,
    pub rgba: Vec<u8>,
    pub png_data_url: String,
}

pub static SCREENSHOT_SESSION: Mutex<Option<CapturedScreen>> = Mutex::new(None);

/// 从整屏 RGBA 缓冲裁剪指定物理像素矩形区域
pub fn crop_rgba(
    rgba: &[u8],
    full_w: u32,
    full_h: u32,
    x: u32,
    y: u32,
    w: u32,
    h: u32,
) -> Result<Vec<u8>, String> {
    if full_w == 0 || full_h == 0 || w == 0 || h == 0 {
        return Err("裁剪尺寸无效".to_string());
    }
    if x >= full_w || y >= full_h {
        return Err("裁剪起点超出屏幕范围".to_string());
    }
    let clamped_w = w.min(full_w - x);
    let clamped_h = h.min(full_h - y);
    let expected = (full_w as usize)
        .checked_mul(full_h as usize)
        .and_then(|v| v.checked_mul(4))
        .ok_or_else(|| "图像尺寸溢出".to_string())?;
    if rgba.len() < expected {
        return Err("原始图像缓冲长度不足".to_string());
    }

    let stride = (full_w as usize) * 4;
    let row_bytes = (clamped_w as usize) * 4;
    let mut out = Vec::with_capacity(row_bytes * (clamped_h as usize));
    for row in y..(y + clamped_h) {
        let start = (row as usize) * stride + (x as usize) * 4;
        out.extend_from_slice(&rgba[start..start + row_bytes]);
    }
    Ok(out)
}

/// 将 RGBA 像素快速编码为 PNG 字节数组
pub fn encode_rgba_to_png(rgba: &[u8], width: u32, height: u32) -> Result<Vec<u8>, String> {
    let mut buf = Vec::new();
    {
        let mut encoder = png::Encoder::new(&mut buf, width, height);
        encoder.set_color(png::ColorType::Rgba);
        encoder.set_depth(png::BitDepth::Eight);
        encoder.set_compression(png::Compression::Fast);
        let mut writer = encoder
            .write_header()
            .map_err(|e| format!("写入 PNG 头失败: {}", e))?;
        writer
            .write_image_data(rgba)
            .map_err(|e| format!("写入 PNG 数据失败: {}", e))?;
    }
    Ok(buf)
}

/// 将 RGBA 像素编码为 `data:image/png;base64,...`
pub fn encode_rgba_to_png_data_url(rgba: &[u8], width: u32, height: u32) -> Result<String, String> {
    let png_bytes = encode_rgba_to_png(rgba, width, height)?;
    Ok(format!(
        "data:image/png;base64,{}",
        BASE64_STANDARD.encode(png_bytes)
    ))
}

/// 使用 Win32 GDI 抓取完整虚拟桌面（支持多显示器与负坐标副屏）
#[cfg(target_os = "windows")]
pub fn capture_virtual_screen() -> Result<CapturedScreen, String> {
    use windows::Win32::Foundation::HWND;
    use windows::Win32::Graphics::Gdi::{
        BitBlt, CreateCompatibleBitmap, CreateCompatibleDC, DeleteDC, DeleteObject, GetDC,
        GetDIBits, ReleaseDC, SelectObject, BITMAPINFO, BITMAPINFOHEADER, DIB_RGB_COLORS, SRCCOPY,
    };
    use windows::Win32::UI::WindowsAndMessaging::{
        GetSystemMetrics, SM_CXVIRTUALSCREEN, SM_CYVIRTUALSCREEN, SM_XVIRTUALSCREEN,
        SM_YVIRTUALSCREEN,
    };

    unsafe {
        let origin_x = GetSystemMetrics(SM_XVIRTUALSCREEN);
        let origin_y = GetSystemMetrics(SM_YVIRTUALSCREEN);
        let width_i32 = GetSystemMetrics(SM_CXVIRTUALSCREEN);
        let height_i32 = GetSystemMetrics(SM_CYVIRTUALSCREEN);
        if width_i32 <= 0 || height_i32 <= 0 {
            return Err("无法获取虚拟屏幕尺寸".to_string());
        }
        let width = width_i32 as u32;
        let height = height_i32 as u32;

        let hdc_screen = GetDC(HWND::default());
        if hdc_screen.is_invalid() {
            return Err("获取屏幕设备上下文失败".to_string());
        }
        let hdc_mem = CreateCompatibleDC(hdc_screen);
        if hdc_mem.is_invalid() {
            ReleaseDC(HWND::default(), hdc_screen);
            return Err("创建内存设备上下文失败".to_string());
        }
        let hbm = CreateCompatibleBitmap(hdc_screen, width_i32, height_i32);
        if hbm.is_invalid() {
            let _ = DeleteDC(hdc_mem);
            ReleaseDC(HWND::default(), hdc_screen);
            return Err("创建兼容位图失败".to_string());
        }

        let old_obj = SelectObject(hdc_mem, hbm);
        let blt_res = BitBlt(
            hdc_mem, 0, 0, width_i32, height_i32, hdc_screen, origin_x, origin_y, SRCCOPY,
        );
        if blt_res.is_err() {
            SelectObject(hdc_mem, old_obj);
            let _ = DeleteObject(hbm);
            let _ = DeleteDC(hdc_mem);
            ReleaseDC(HWND::default(), hdc_screen);
            return Err("屏幕位图拷贝（BitBlt）失败".to_string());
        }

        let row_bytes = (width as usize) * 4;
        let buf_len = row_bytes * (height as usize);
        let mut bgra = vec![0u8; buf_len];

        let mut bmi = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: width_i32,
                // 负值表示自顶向下 DIB（第 0 行在屏幕最上方）
                biHeight: -height_i32,
                biPlanes: 1,
                biBitCount: 32,
                biCompression: 0, // BI_RGB
                biSizeImage: buf_len as u32,
                biXPelsPerMeter: 0,
                biYPelsPerMeter: 0,
                biClrUsed: 0,
                biClrImportant: 0,
            },
            ..Default::default()
        };

        let copied = GetDIBits(
            hdc_mem,
            hbm,
            0,
            height,
            Some(bgra.as_mut_ptr().cast()),
            &mut bmi,
            DIB_RGB_COLORS,
        );

        SelectObject(hdc_mem, old_obj);
        let _ = DeleteObject(hbm);
        let _ = DeleteDC(hdc_mem);
        ReleaseDC(HWND::default(), hdc_screen);

        if copied == 0 {
            return Err("读取屏幕像素（GetDIBits）失败".to_string());
        }

        // BGRA -> RGBA，并固定 alpha=255
        for px in bgra.chunks_exact_mut(4) {
            px.swap(0, 2);
            px[3] = 255;
        }
        let png_data_url = encode_rgba_to_png_data_url(&bgra, width, height)?;
        Ok(CapturedScreen {
            origin_x,
            origin_y,
            width,
            height,
            rgba: bgra,
            png_data_url,
        })
    }
}

#[cfg(not(target_os = "windows"))]
pub fn capture_virtual_screen() -> Result<CapturedScreen, String> {
    Err("当前系统暂不支持内置拉框截图，请先将图片复制到剪贴板".to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn crop_and_encode_png_roundtrip() {
        // 4x2 图像，每个像素 4 字节
        let mut img = vec![0u8; 4 * 2 * 4];
        // 第二行第 2 列（x=1, y=1）设为红色
        let idx = (4 + 1) * 4;
        img[idx] = 255;
        img[idx + 3] = 255;

        let cropped = crop_rgba(&img, 4, 2, 1, 1, 2, 1).unwrap();
        assert_eq!(cropped.len(), 2 * 1 * 4);
        assert_eq!(&cropped[0..4], &[255, 0, 0, 255]);

        let url = encode_rgba_to_png_data_url(&cropped, 2, 1).unwrap();
        assert!(url.starts_with("data:image/png;base64,"));
    }
}
