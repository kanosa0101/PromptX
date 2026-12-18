//! 轻量系统剪贴板监听器（带防回环抑振与去重，仅记录纯文本历史）
//!
//! Windows 下通过 `GetClipboardSequenceNumber()` 实现 O(1) 无锁变化检测，
//! 仅在系统剪贴板序列号变化且不在内部粘贴抑制窗口内时读取文本并落盘。

use crate::models::ClipboardEntry;
use crate::services::paste_rules::foreground_process_name;
use crate::services::storage::StorageService;
use crate::AppState;
use chrono::Utc;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use tauri::{Emitter, Manager};
use tauri_plugin_clipboard_manager::ClipboardExt;
use uuid::Uuid;

/// 剪贴板文本历史最大条数（未置顶部分自动淘汰，置顶条目常驻）
pub const MAX_CLIPBOARD_HISTORY: usize = 200;
/// 忽略超长巨型文本（防止数 MB 日志拖慢 JSON 读写）
const MAX_ENTRY_CHARS: usize = 100_000;

/// 内部粘贴/写回触发时的防回环截止毫秒时间戳
static SUPPRESS_UNTIL_EPOCH_MS: AtomicU64 = AtomicU64::new(0);
/// 用户手动暂停监听标记（快捷键或工具栏按钮控制）
static MONITOR_PAUSED: AtomicBool = AtomicBool::new(false);

fn now_epoch_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

/// 标记接下来的 `ms` 毫秒内剪贴板变动属于应用内部操作（输出/还原/复制），禁止二次收录进历史
pub fn suppress_capture_for(ms: u64) {
    let target = now_epoch_ms().saturating_add(ms);
    let _ = SUPPRESS_UNTIL_EPOCH_MS.fetch_max(target, Ordering::SeqCst);
}

pub fn is_capture_suppressed() -> bool {
    now_epoch_ms() < SUPPRESS_UNTIL_EPOCH_MS.load(Ordering::SeqCst)
}

pub fn set_monitor_paused(paused: bool) {
    MONITOR_PAUSED.store(paused, Ordering::SeqCst);
}

pub fn is_monitor_paused() -> bool {
    MONITOR_PAUSED.load(Ordering::SeqCst)
}

#[cfg(target_os = "windows")]
fn clipboard_seq_number() -> u32 {
    unsafe { windows::Win32::System::DataExchange::GetClipboardSequenceNumber() }
}

/// 写入一条新的剪贴板文本记录；若与最近一条内容相同或为空则返回 Ok(false)
pub fn record_clipboard_entry(
    storage: &StorageService,
    text: String,
    source_app: Option<String>,
) -> Result<bool, String> {
    if text.trim().is_empty() || text.chars().count() > MAX_ENTRY_CHARS {
        return Ok(false);
    }

    let mut data = storage.load().map_err(|e| e.to_string())?;
    let now = Utc::now();

    // 若与任意已有条目文本完全一致：直接上移刷新时间（若原先在前 1 条且来源相同则无变化）
    if let Some(pos) = data.clipboard_history.iter().position(|e| e.text == text) {
        if pos == 0 {
            return Ok(false);
        }
        let mut existing = data.clipboard_history.remove(pos);
        existing.updated_at = now;
        if source_app.is_some() {
            existing.source_app = source_app;
        }
        data.clipboard_history.insert(0, existing);
    } else {
        let entry = ClipboardEntry {
            id: Uuid::new_v4().to_string(),
            text,
            source_app,
            pinned: false,
            usage_count: 0,
            created_at: now,
            updated_at: now,
        };
        data.clipboard_history.insert(0, entry);
    }

    trim_clipboard_history(&mut data.clipboard_history);
    storage.save(data).map_err(|e| e.to_string())?;
    Ok(true)
}

pub(crate) fn trim_clipboard_history(entries: &mut Vec<ClipboardEntry>) {
    if entries.len() <= MAX_CLIPBOARD_HISTORY {
        return;
    }
    // 先淘汰未置顶的最旧条目（索引越靠后越旧）
    let mut i = entries.len();
    while entries.len() > MAX_CLIPBOARD_HISTORY && i > 0 {
        i -= 1;
        if !entries[i].pinned {
            entries.remove(i);
        }
    }
}

/// 启动后台剪贴板监听线程（在 setup 钩子中调用一次）
pub fn start_clipboard_monitor(app: tauri::AppHandle) {
    std::thread::spawn(move || {
        #[cfg(target_os = "windows")]
        let mut last_seq = clipboard_seq_number();
        let mut last_text = app.clipboard().read_text().ok().unwrap_or_default();

        loop {
            #[cfg(target_os = "windows")]
            std::thread::sleep(Duration::from_millis(350));
            #[cfg(not(target_os = "windows"))]
            std::thread::sleep(Duration::from_millis(750));

            if is_monitor_paused() || is_capture_suppressed() {
                #[cfg(target_os = "windows")]
                {
                    last_seq = clipboard_seq_number();
                }
                continue;
            }

            let enabled = {
                let state = app.state::<AppState>();
                let storage = state.storage.read();
                storage
                    .load_arc()
                    .map(|d| d.settings.clipboard_monitor_enabled)
                    .unwrap_or(true)
            };
            if !enabled {
                #[cfg(target_os = "windows")]
                {
                    last_seq = clipboard_seq_number();
                }
                continue;
            }

            #[cfg(target_os = "windows")]
            {
                let cur_seq = clipboard_seq_number();
                if cur_seq == last_seq {
                    continue;
                }
                last_seq = cur_seq;
            }

            let Ok(text) = app.clipboard().read_text() else {
                continue;
            };
            if text.trim().is_empty() || text == last_text {
                continue;
            }
            last_text = text.clone();

            let source_app = foreground_process_name();
            let app_clone = app.clone();
            let changed = {
                let state = app_clone.state::<AppState>();
                let storage = state.storage.write();
                record_clipboard_entry(&storage, text, source_app).unwrap_or(false)
            };

            if changed {
                if let Some(win) = app.get_webview_window("main") {
                    let _ = win.emit("clipboard-history-updated", serde_json::json!({}));
                }
                if let Some(capsule) = app.get_webview_window("capsule") {
                    let _ = capsule.emit("clipboard-pulse", serde_json::json!({}));
                }
            }
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dedupes_and_preserves_pinned_entries() {
        let dir = tempfile::tempdir().unwrap();
        let storage = StorageService::new_at_dir(dir.path().to_path_buf());

        assert!(record_clipboard_entry(&storage, "alpha".into(), Some("wt.exe".into())).unwrap());
        // 相同文本排首位不重复写入
        assert!(!record_clipboard_entry(&storage, "alpha".into(), None).unwrap());
        assert!(record_clipboard_entry(&storage, "beta".into(), None).unwrap());
        // 再次复制 alpha 应将其提到首位而不产生重复项
        assert!(record_clipboard_entry(&storage, "alpha".into(), None).unwrap());

        let data = storage.load().unwrap();
        assert_eq!(data.clipboard_history.len(), 2);
        assert_eq!(data.clipboard_history[0].text, "alpha");
        assert_eq!(data.clipboard_history[1].text, "beta");
    }

    #[test]
    fn trim_keeps_pinned_above_unpinned_cap() {
        let now = Utc::now();
        let mut entries: Vec<ClipboardEntry> = (0..205)
            .map(|i| ClipboardEntry {
                id: format!("id_{i}"),
                text: format!("text_{i}"),
                source_app: None,
                pinned: i == 204,
                usage_count: 0,
                created_at: now,
                updated_at: now,
            })
            .collect();

        trim_clipboard_history(&mut entries);
        assert_eq!(entries.len(), MAX_CLIPBOARD_HISTORY);
        assert!(entries.iter().any(|e| e.id == "id_204" && e.pinned));
    }
}
