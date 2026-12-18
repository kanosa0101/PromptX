//! 分应用粘贴定制规则解析与目标进程识别
//!
//! 解决终端（WindowsTerminal / PowerShell / cmd / Alacritty 等）与部分 IDE 无法响应 Ctrl+V
//! 或读取剪贴板较慢导致的粘贴失败问题。

use crate::commands::clipboard::RESTORE_DELAY_MS;
use crate::models::AppPasteRule;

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

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResolvedPasteBehavior {
    pub use_ctrl_shift_v: bool,
    pub force_plain_text: bool,
    pub delay_ms: u64,
}

impl Default for ResolvedPasteBehavior {
    fn default() -> Self {
        Self {
            use_ctrl_shift_v: false,
            force_plain_text: false,
            delay_ms: RESTORE_DELAY_MS,
        }
    }
}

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

fn is_terminal_exe(exe_lower: &str) -> bool {
    DEFAULT_TERMINAL_EXES
        .iter()
        .any(|t| exe_lower == *t || exe_lower.contains(t.trim_end_matches(".exe")))
}

/// 依据前台进程与用户配置的规则解析粘贴方式
pub fn resolve_paste_behavior(
    process_name: Option<&str>,
    rules: &[AppPasteRule],
) -> ResolvedPasteBehavior {
    let exe_lower = process_name
        .map(|s| s.trim().to_lowercase())
        .unwrap_or_default();

    if !exe_lower.is_empty() {
        for rule in rules {
            let pat = rule.app_pattern.trim().to_lowercase();
            if pat.is_empty() {
                continue;
            }
            if exe_lower.contains(&pat) {
                let use_ctrl_shift_v = match rule.shortcut_mode.as_str() {
                    "ctrl_shift_v" => true,
                    "ctrl_v" => false,
                    _ => is_terminal_exe(&exe_lower),
                };
                return ResolvedPasteBehavior {
                    use_ctrl_shift_v,
                    force_plain_text: rule.format_mode == "plain",
                    delay_ms: rule.delay_ms.clamp(150, 5_000),
                };
            }
        }
    }

    ResolvedPasteBehavior {
        use_ctrl_shift_v: !exe_lower.is_empty() && is_terminal_exe(&exe_lower),
        force_plain_text: false,
        delay_ms: RESTORE_DELAY_MS,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn terminal_defaults_to_ctrl_shift_v() {
        let res = resolve_paste_behavior(Some("WindowsTerminal.exe"), &[]);
        assert!(res.use_ctrl_shift_v);
        assert_eq!(res.delay_ms, RESTORE_DELAY_MS);
    }

    #[test]
    fn browser_defaults_to_ctrl_v() {
        let res = resolve_paste_behavior(Some("chrome.exe"), &[]);
        assert!(!res.use_ctrl_shift_v);
        assert!(!res.force_plain_text);
    }

    #[test]
    fn user_rule_overrides_shortcut_format_and_delay() {
        let rules = vec![AppPasteRule {
            id: "r1".to_string(),
            app_pattern: "wt.exe".to_string(),
            shortcut_mode: "ctrl_v".to_string(),
            format_mode: "plain".to_string(),
            delay_ms: 900,
        }];
        let res = resolve_paste_behavior(Some("wt.exe"), &rules);
        assert!(!res.use_ctrl_shift_v);
        assert!(res.force_plain_text);
        assert_eq!(res.delay_ms, 900);
    }
}
