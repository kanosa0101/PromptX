//! 客户端端到端加密（E2EE）WebDAV 增量同步服务
//!
//! 加密格式与扩展端 `shared/cryptoSync.ts` 完全兼容：
//! - KDF: Argon2id (m = 19456 KiB, t = 2, p = 1, dkLen = 32, 16-byte random salt)
//! - AEAD: XChaCha20-Poly1305 (24-byte random nonce)
//! - 仅同步 spaces / prompts / clipboardHistory，API Key 与各类凭据绝不离开本机。

use crate::models::{ClipboardEntry, Prompt, Space, WebDavSettings};
use argon2::{Algorithm, Argon2, Params, Version};
use base64::{engine::general_purpose::STANDARD as B64, Engine as _};
use chacha20poly1305::{
    aead::{Aead, KeyInit},
    XChaCha20Poly1305, XNonce,
};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

pub const E2EE_ARGON2_M: u32 = 19456;
pub const E2EE_ARGON2_T: u32 = 2;
pub const E2EE_ARGON2_P: u32 = 1;
pub const WEBDAV_SYNC_FILENAME: &str = "promptx-sync.v1.enc.json";

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EncryptedSyncEnvelope {
    pub version: u32,
    pub kdf: String,
    pub cipher: String,
    pub m: u32,
    pub t: u32,
    pub p: u32,
    pub salt: String,
    pub nonce: String,
    pub ciphertext: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SyncedVaultPayload {
    pub version: u32,
    #[serde(rename = "syncedAt")]
    pub synced_at: String,
    pub spaces: Vec<Space>,
    pub prompts: Vec<Prompt>,
    #[serde(rename = "clipboardHistory", default)]
    pub clipboard_history: Vec<ClipboardEntry>,
}

fn derive_key(passphrase: &str, salt: &[u8], m: u32, t: u32, p: u32) -> Result<[u8; 32], String> {
    if passphrase.is_empty() {
        return Err("请填写端到端加密主口令".to_string());
    }
    let params = Params::new(m, t, p, Some(32)).map_err(|e| e.to_string())?;
    let argon = Argon2::new(Algorithm::Argon2id, Version::V0x13, params);
    let mut key = [0u8; 32];
    argon
        .hash_password_into(passphrase.as_bytes(), salt, &mut key)
        .map_err(|e| format!("Argon2id 密钥派生失败: {}", e))?;
    Ok(key)
}

pub fn encrypt_sync_payload(
    payload: &SyncedVaultPayload,
    passphrase: &str,
) -> Result<String, String> {
    let mut salt = [0u8; 16];
    let mut nonce = [0u8; 24];
    getrandom::getrandom(&mut salt).map_err(|e| e.to_string())?;
    getrandom::getrandom(&mut nonce).map_err(|e| e.to_string())?;

    let key = derive_key(
        passphrase,
        &salt,
        E2EE_ARGON2_M,
        E2EE_ARGON2_T,
        E2EE_ARGON2_P,
    )?;
    let plaintext = serde_json::to_string(payload).map_err(|e| e.to_string())?;
    let cipher = XChaCha20Poly1305::new((&key).into());
    let ciphertext = cipher
        .encrypt(XNonce::from_slice(&nonce), plaintext.as_bytes())
        .map_err(|e| format!("XChaCha20-Poly1305 加密失败: {}", e))?;

    let envelope = EncryptedSyncEnvelope {
        version: 1,
        kdf: "argon2id".to_string(),
        cipher: "xchacha20poly1305".to_string(),
        m: E2EE_ARGON2_M,
        t: E2EE_ARGON2_T,
        p: E2EE_ARGON2_P,
        salt: B64.encode(salt),
        nonce: B64.encode(nonce),
        ciphertext: B64.encode(ciphertext),
    };
    serde_json::to_string_pretty(&envelope).map_err(|e| e.to_string())
}

pub fn decrypt_sync_payload(
    envelope_json: &str,
    passphrase: &str,
) -> Result<SyncedVaultPayload, String> {
    let envelope: EncryptedSyncEnvelope =
        serde_json::from_str(envelope_json).map_err(|e| format!("加密信封解析失败: {}", e))?;
    if envelope.version != 1 || envelope.kdf != "argon2id" || envelope.cipher != "xchacha20poly1305"
    {
        return Err("不支持的 WebDAV 加密协议版本".to_string());
    }

    let salt = B64
        .decode(&envelope.salt)
        .map_err(|_| "盐值格式损坏".to_string())?;
    let nonce = B64
        .decode(&envelope.nonce)
        .map_err(|_| "Nonce 格式损坏".to_string())?;
    if nonce.len() != 24 {
        return Err("Nonce 长度无效".to_string());
    }
    let ciphertext = B64
        .decode(&envelope.ciphertext)
        .map_err(|_| "密文格式损坏".to_string())?;

    let key = derive_key(
        passphrase,
        &salt,
        envelope.m.max(1024),
        envelope.t.max(1),
        envelope.p.max(1),
    )?;
    let cipher = XChaCha20Poly1305::new((&key).into());
    let plaintext = cipher
        .decrypt(XNonce::from_slice(&nonce), ciphertext.as_slice())
        .map_err(|_| "WebDAV 解密失败：主口令错误或远端数据已损坏".to_string())?;

    serde_json::from_slice::<SyncedVaultPayload>(&plaintext)
        .map_err(|e| format!("同步数据解码失败: {}", e))
}

fn ts_ms(dt: DateTime<Utc>) -> i64 {
    dt.timestamp_millis()
}

/// 按 ID + updatedAt（Last-Write-Wins）确定性双向合并本地与远端数据
pub fn merge_synced_payload(
    local: SyncedVaultPayload,
    remote: SyncedVaultPayload,
) -> SyncedVaultPayload {
    let mut space_map: HashMap<String, Space> = remote
        .spaces
        .into_iter()
        .map(|s| (s.id.clone(), s))
        .collect();
    for s in local.spaces {
        match space_map.get(&s.id) {
            Some(existing) if ts_ms(existing.updated_at) > ts_ms(s.updated_at) => {}
            _ => {
                space_map.insert(s.id.clone(), s);
            }
        }
    }
    let mut spaces: Vec<Space> = space_map.into_values().collect();
    spaces.sort_by_key(|s| s.order);

    let mut prompt_map: HashMap<String, Prompt> = remote
        .prompts
        .into_iter()
        .map(|p| (p.id.clone(), p))
        .collect();
    for p in local.prompts {
        match prompt_map.get(&p.id) {
            Some(existing) if ts_ms(existing.updated_at) > ts_ms(p.updated_at) => {}
            _ => {
                prompt_map.insert(p.id.clone(), p);
            }
        }
    }

    let mut clip_map: HashMap<String, ClipboardEntry> = remote
        .clipboard_history
        .into_iter()
        .map(|c| (c.id.clone(), c))
        .collect();
    for c in local.clipboard_history {
        match clip_map.get(&c.id) {
            Some(existing) if ts_ms(existing.updated_at) > ts_ms(c.updated_at) => {}
            _ => {
                clip_map.insert(c.id.clone(), c);
            }
        }
    }
    let mut clipboard_history: Vec<ClipboardEntry> = clip_map.into_values().collect();
    clipboard_history.sort_by(|a, b| b.created_at.cmp(&a.created_at));
    clipboard_history.truncate(crate::services::clipboard_monitor::MAX_CLIPBOARD_HISTORY);

    SyncedVaultPayload {
        version: 1,
        synced_at: Utc::now().to_rfc3339(),
        spaces,
        prompts: prompt_map.into_values().collect(),
        clipboard_history,
    }
}

pub fn build_webdav_file_url(base_url: &str) -> Result<String, String> {
    let trimmed = base_url.trim().trim_end_matches('/');
    if trimmed.is_empty() {
        return Err("请填写 WebDAV 地址".to_string());
    }
    if trimmed.ends_with(".json") || trimmed.ends_with(".enc") {
        Ok(trimmed.to_string())
    } else {
        Ok(format!("{}/{}", trimmed, WEBDAV_SYNC_FILENAME))
    }
}

/// 执行完整的拉取 → 解密合并 → 加密上传双向 WebDAV 同步
pub async fn sync_webdav_roundtrip(
    config: &WebDavSettings,
    local: SyncedVaultPayload,
) -> Result<SyncedVaultPayload, String> {
    if config.sync_passphrase.trim().is_empty() {
        return Err("请先填写端到端加密主口令".to_string());
    }
    let target_url = build_webdav_file_url(&config.url)?;
    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(30))
        .build()
        .map_err(|e| e.to_string())?;

    let mut get_req = client.get(&target_url);
    if !config.username.is_empty() || !config.password.is_empty() {
        get_req = get_req.basic_auth(&config.username, Some(&config.password));
    }

    let get_resp = get_req
        .send()
        .await
        .map_err(|e| format!("连接 WebDAV 失败: {}", e))?;

    let merged = if get_resp.status().is_success() {
        let body = get_resp.text().await.map_err(|e| e.to_string())?;
        if body.trim().is_empty() {
            local
        } else {
            let passphrase = config.sync_passphrase.clone();
            let remote =
                tokio::task::spawn_blocking(move || decrypt_sync_payload(&body, &passphrase))
                    .await
                    .map_err(|e| e.to_string())??;
            merge_synced_payload(local, remote)
        }
    } else if get_resp.status().as_u16() == 404 {
        local
    } else {
        return Err(format!(
            "WebDAV 拉取失败（HTTP {}）",
            get_resp.status().as_u16()
        ));
    };

    let passphrase = config.sync_passphrase.clone();
    let payload_for_encrypt = merged.clone();
    let encrypted = tokio::task::spawn_blocking(move || {
        encrypt_sync_payload(&payload_for_encrypt, &passphrase)
    })
    .await
    .map_err(|e| e.to_string())??;

    let mut put_req = client
        .put(&target_url)
        .header("Content-Type", "application/json; charset=utf-8")
        .body(encrypted);
    if !config.username.is_empty() || !config.password.is_empty() {
        put_req = put_req.basic_auth(&config.username, Some(&config.password));
    }
    let put_resp = put_req
        .send()
        .await
        .map_err(|e| format!("WebDAV 上传失败: {}", e))?;

    if !put_resp.status().is_success() {
        return Err(format!(
            "WebDAV 上传失败（HTTP {}）",
            put_resp.status().as_u16()
        ));
    }

    Ok(merged)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::AppData;

    #[test]
    fn encrypt_decrypt_roundtrip_and_wrong_key() {
        let defaults = AppData::default();
        let payload = SyncedVaultPayload {
            version: 1,
            synced_at: Utc::now().to_rfc3339(),
            spaces: defaults.spaces,
            prompts: defaults.prompts,
            clipboard_history: Vec::new(),
        };

        let env = encrypt_sync_payload(&payload, "super-secret-pass").unwrap();
        assert!(!env.contains("代码解释"));

        let back = decrypt_sync_payload(&env, "super-secret-pass").unwrap();
        assert_eq!(back.prompts.len(), payload.prompts.len());
        assert!(decrypt_sync_payload(&env, "wrong-pass").is_err());
    }
}
