//! 端到端加密 WebDAV 双向同步命令

use crate::services::secret::attach_all_secrets;
use crate::services::webdav_sync::{sync_webdav_roundtrip, SyncedVaultPayload};
use crate::AppState;
use chrono::Utc;
use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager, State};

#[derive(Debug, Clone, Serialize)]
pub struct WebDavSyncResult {
    pub prompts_count: usize,
    pub spaces_count: usize,
    pub clipboard_count: usize,
    #[serde(rename = "syncedAt")]
    pub synced_at: String,
}

#[tauri::command]
pub async fn sync_webdav(
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<WebDavSyncResult, String> {
    let (settings, local_payload) = {
        let storage = state.storage.read();
        let data = storage.load().map_err(|e| e.to_string())?;
        let payload = SyncedVaultPayload {
            version: 1,
            synced_at: Utc::now().to_rfc3339(),
            spaces: data.spaces,
            prompts: data.prompts,
            clipboard_history: data.clipboard_history,
        };
        (data.settings, payload)
    };

    let settings_with_secrets =
        tauri::async_runtime::spawn_blocking(move || attach_all_secrets(settings))
            .await
            .map_err(|e| e.to_string())?;

    let merged = sync_webdav_roundtrip(&settings_with_secrets.webdav, local_payload).await?;
    let prompts_count = merged.prompts.len();
    let spaces_count = merged.spaces.len();
    let clipboard_count = merged.clipboard_history.len();
    let synced_at = merged.synced_at.clone();

    let storage = state.storage.clone();
    let synced_at_copy = synced_at.clone();
    tauri::async_runtime::spawn_blocking(move || {
        let storage = storage.write();
        let mut data = storage.load().map_err(|e| e.to_string())?;
        data.spaces = merged.spaces;
        data.prompts = merged.prompts;
        data.clipboard_history = merged.clipboard_history;
        crate::commands::ai::trim_ai_history(&mut data.prompts);
        data.settings.webdav.last_sync_at = Some(synced_at_copy);
        data.settings.webdav.last_sync_status = Some("ok".to_string());
        storage.save(data).map_err(|e| e.to_string())
    })
    .await
    .map_err(|e| e.to_string())??;

    if let Some(win) = app.get_webview_window("main") {
        let _ = win.emit("clipboard-history-updated", serde_json::json!({}));
    }

    Ok(WebDavSyncResult {
        prompts_count,
        spaces_count,
        clipboard_count,
        synced_at,
    })
}
