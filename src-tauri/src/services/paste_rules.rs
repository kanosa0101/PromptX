//! 静默终端粘贴检测
//!
//! 自动识别 Windows Terminal / PowerShell / cmd / Alacritty 等终端进程并使用 Ctrl+Shift+V，
//! 无需用户手工配置复杂的分应用规则表单。

/// 常见默认需要 Ctrl+Shift+V 粘贴的终端进程（小写）
const DEFAULT_TERMINAL_EXES: &[&str] = &[
    "windowsterminal.exe",
    "wt.exe",
    "cmd.exe",
    "powershell.exe",
    "pwsh.exe",
    "alacritty.exe",
    "wezterm-gui.exe",
    "mintty.exe",
    "conemu64.exe",
    "tabby.exe",
];

/// 获取当前前台窗口所属的可执行文件名（如 `WindowsTerminal.exe`）
#[cfg(target_os = "windows")]
pub fn foreground_process_name() -> Option<String> {
    use windows::Win32::Foundation::{CloseHandle, HWND};
    use windows::Win32::System::Threading::{
        OpenProcess, QueryFullProcessImageNameW, PROCESS_NAME_WIN32,
        PROCESS_QUERY_LIMITED_INFORMATION,
    };
    use windows::Win32::UI::WindowsAndMessaging::{GetForegroundWindow, GetWindowThreadProcessId};

    unsafe {
        let hwnd: HWND = GetForegroundWindow();
        if hwnd.0.is_null() {
            return None;
        }
        let mut pid: u32 = 0;
        GetWindowThreadProcessId(hwnd, Some(&mut pid));
        if pid == 0 {
            return None;
        }
        let handle = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid).ok()?;
        let mut buf = [0u16; 512];
        let mut len = buf.len() as u32;
        let ok = QueryFullProcessImageNameW(
            handle,
            PROCESS_NAME_WIN32,
            windows::core::PWSTR(buf.as_mut_ptr()),
            &mut len,
        )
        .is_ok();
        let _ = CloseHandle(handle);
        if !ok || len == 0 {
            return None;
        }
        let full = String::from_utf16_lossy(&buf[..len as usize]);
        std::path::Path::new(&full)
            .file_name()
            .and_then(|s| s.to_str())
            .map(|s| s.to_string())
    }
}

#[cfg(not(target_os = "windows"))]
pub fn foreground_process_name() -> Option<String> {
    None
}

/// 判断目标进程是否应自动改用 Ctrl+Shift+V 粘贴
pub fn should_use_ctrl_shift_v(process_name: Option<&str>) -> bool {
    let exe_lower = process_name
        .map(|s| s.trim().to_lowercase())
        .unwrap_or_default();
    if exe_lower.is_empty() {
        return false;
    }
    DEFAULT_TERMINAL_EXES
        .iter()
        .any(|t| exe_lower == *t || exe_lower.contains(t.trim_end_matches(".exe")))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn terminal_defaults_to_ctrl_shift_v() {
        assert!(should_use_ctrl_shift_v(Some("WindowsTerminal.exe")));
        assert!(should_use_ctrl_shift_v(Some("pwsh.exe")));
    }

    #[test]
    fn browser_defaults_to_ctrl_v() {
        assert!(!should_use_ctrl_shift_v(Some("chrome.exe")));
        assert!(!should_use_ctrl_shift_v(None));
    }
}
