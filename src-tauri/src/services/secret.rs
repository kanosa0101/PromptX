//! AI API Key 的安全存储
//!
//! Windows：写入系统凭据管理器（Credential Manager），data.json 不再落盘明文。
//! 其他平台暂保持随 data.json 明文存储（应用当前仅正式支持 Windows；
//! macOS/Linux 支持落地时在此接入对应后端即可，命令层无需改动）。
//!
//! 兼容迁移策略：旧版本 data.json 中的明文 key 在启动时与保存设置时
//! 自动挪入钥匙串并从 data.json 清除；钥匙串不可用时优雅回退为原行为。

/// API Key 存取抽象（便于测试注入内存实现）
pub trait ApiKeyStore: Send + Sync {
    fn save(&self, key: &str) -> Result<(), String>;
    /// Ok(None) 表示钥匙串中没有存储值
    fn load(&self) -> Result<Option<String>, String>;
    fn delete(&self) -> Result<(), String>;
}

#[cfg(target_os = "windows")]
const SERVICE: &str = "PromptX";
#[cfg(target_os = "windows")]
const USER: &str = "ai_api_key";
#[cfg(target_os = "windows")]
const USER_WEBDAV_PASSWORD: &str = "webdav_password";
#[cfg(target_os = "windows")]
const USER_WEBDAV_PASSPHRASE: &str = "webdav_passphrase";

/// 串行化 Windows 凭据管理器访问：keyring-rs 文档注明同条目多线程并发读写不保序
#[cfg(target_os = "windows")]
static KEYCHAIN_LOCK: parking_lot::Mutex<()> = parking_lot::Mutex::new(());

/// Windows 凭据管理器实现（支持按 user 键区分 AI API Key / WebDAV 密码 / E2EE 口令）
#[cfg(target_os = "windows")]
pub struct OsKeychainStore {
    user: &'static str,
}

#[cfg(target_os = "windows")]
impl OsKeychainStore {
    pub const fn for_user(user: &'static str) -> Self {
        Self { user }
    }
}

#[cfg(target_os = "windows")]
impl ApiKeyStore for OsKeychainStore {
    fn save(&self, key: &str) -> Result<(), String> {
        let _guard = KEYCHAIN_LOCK.lock();
        let result = keyring::Entry::new(SERVICE, self.user)
            .and_then(|e| e.set_password(key))
            .map_err(|e| e.to_string());
        if let Err(ref e) = result {
            crate::commands::ai::debug_log(&format!(
                "凭据管理器写入失败 ({})，将回退 data.json 存储: {}",
                self.user, e
            ));
        }
        result
    }

    fn load(&self) -> Result<Option<String>, String> {
        let _guard = KEYCHAIN_LOCK.lock();
        let entry = keyring::Entry::new(SERVICE, self.user).map_err(|e| {
            let msg = e.to_string();
            crate::commands::ai::debug_log(&format!("凭据管理器初始化失败: {}", msg));
            msg
        })?;
        match entry.get_password() {
            Ok(v) => Ok(Some(v)),
            Err(keyring::Error::NoEntry) => Ok(None),
            Err(e) => {
                let msg = e.to_string();
                crate::commands::ai::debug_log(&format!("凭据管理器读取失败: {}", msg));
                Err(msg)
            }
        }
    }

    fn delete(&self) -> Result<(), String> {
        let _guard = KEYCHAIN_LOCK.lock();
        let entry = keyring::Entry::new(SERVICE, self.user).map_err(|e| e.to_string())?;
        let result = match entry.delete_credential() {
            Ok(()) => Ok(()),
            Err(keyring::Error::NoEntry) => Ok(()),
            Err(e) => Err(e.to_string()),
        };
        if let Err(ref e) = result {
            crate::commands::ai::debug_log(&format!("凭据管理器删除失败: {}", e));
        }
        result
    }
}

/// 非 Windows 占位实现：所有写操作失败 → 命令层回退为明文随 data.json 存储
#[cfg(not(target_os = "windows"))]
pub struct OsKeychainStore;

#[cfg(not(target_os = "windows"))]
impl OsKeychainStore {
    pub const fn for_user(_user: &'static str) -> Self {
        Self
    }
}

#[cfg(not(target_os = "windows"))]
impl ApiKeyStore for OsKeychainStore {
    fn save(&self, _key: &str) -> Result<(), String> {
        Err("当前平台未接入系统钥匙串".to_string())
    }

    fn load(&self) -> Result<Option<String>, String> {
        Ok(None)
    }

    fn delete(&self) -> Result<(), String> {
        Err("当前平台未接入系统钥匙串".to_string())
    }
}

/// 系统钥匙串实例（AI API Key）
pub fn keychain() -> OsKeychainStore {
    #[cfg(target_os = "windows")]
    {
        OsKeychainStore::for_user(USER)
    }
    #[cfg(not(target_os = "windows"))]
    {
        OsKeychainStore
    }
}

/// WebDAV 密码凭据实例
pub fn webdav_password_store() -> OsKeychainStore {
    #[cfg(target_os = "windows")]
    {
        OsKeychainStore::for_user(USER_WEBDAV_PASSWORD)
    }
    #[cfg(not(target_os = "windows"))]
    {
        OsKeychainStore
    }
}

/// WebDAV E2EE 主口令凭据实例
pub fn webdav_passphrase_store() -> OsKeychainStore {
    #[cfg(target_os = "windows")]
    {
        OsKeychainStore::for_user(USER_WEBDAV_PASSPHRASE)
    }
    #[cfg(not(target_os = "windows"))]
    {
        OsKeychainStore
    }
}

/// 将 key 存入钥匙串并回读校验，确认可被持久化读回后才返回 true。
/// 避免存储层静默丢弃时仍清空 data.json 明文而丢失密钥；
/// 若钥匙串中已保存完全相同的 key，则跳过冗余写入直接返回 true。
fn persist_key_verified(key: &str, store: &dyn ApiKeyStore) -> bool {
    if let Ok(Some(existing)) = store.load() {
        if existing == key {
            return true;
        }
    }
    if store.save(key).is_err() {
        return false;
    }
    matches!(store.load(), Ok(Some(ref loaded)) if loaded == key)
}

/// update_settings 路径：把明文 key 从 Settings 中剥离到钥匙串。
/// 成功后返回的 Settings 中 key 字段为空（持久化用）；
/// 钥匙串不可用或回读校验失败时原样返回（回退为随 data.json 明文存储）。
pub fn stash_api_key(
    mut settings: crate::models::Settings,
    store: &dyn ApiKeyStore,
) -> crate::models::Settings {
    if settings.ai_api_key.is_empty() {
        // 用户清空了 key：同步删除钥匙串中的旧值（失败不影响）
        let _ = store.delete();
        return settings;
    }
    if persist_key_verified(&settings.ai_api_key, store) {
        settings.ai_api_key = String::new();
    }
    settings
}

/// get_settings 路径：把钥匙串中的 key 附加到返回值给前端。
/// 钥匙串无值/不可用时保留 data.json 中的值（可能是旧版明文遗留或回退存储，
/// 将在下次保存设置时由 stash_api_key 尝试迁移）。
pub fn attach_api_key(
    mut settings: crate::models::Settings,
    store: &dyn ApiKeyStore,
) -> crate::models::Settings {
    match store.load() {
        Ok(Some(key)) if !key.is_empty() => {
            settings.ai_api_key = key;
            settings
        }
        _ => settings,
    }
}

/// 启动迁移：把旧版 data.json 中的明文 key 挪入钥匙串并清空落盘值。
/// 钥匙串不可用时保持原状。返回 true 表示发生了迁移（用于日志）。
pub fn migrate_plaintext_key(data: &mut crate::models::AppData, store: &dyn ApiKeyStore) -> bool {
    if data.settings.ai_api_key.is_empty() {
        return false;
    }
    if persist_key_verified(&data.settings.ai_api_key, store) {
        data.settings.ai_api_key = String::new();
        return true;
    }
    false
}

/// 剥离全部本地凭据（AI API Key + WebDAV 密码 + WebDAV E2EE 口令）到系统钥匙串
pub fn stash_all_secrets(mut settings: crate::models::Settings) -> crate::models::Settings {
    settings = stash_api_key(settings, &keychain());

    let pw_store = webdav_password_store();
    if settings.webdav.password.is_empty() {
        let _ = pw_store.delete();
    } else if persist_key_verified(&settings.webdav.password, &pw_store) {
        settings.webdav.password = String::new();
    }

    let pp_store = webdav_passphrase_store();
    if settings.webdav.sync_passphrase.is_empty() {
        let _ = pp_store.delete();
    } else if persist_key_verified(&settings.webdav.sync_passphrase, &pp_store) {
        settings.webdav.sync_passphrase = String::new();
    }

    settings
}

/// 读取并回填全部本地凭据到内存 Settings 视图
pub fn attach_all_secrets(mut settings: crate::models::Settings) -> crate::models::Settings {
    settings = attach_api_key(settings, &keychain());
    if let Ok(Some(pw)) = webdav_password_store().load() {
        if !pw.is_empty() {
            settings.webdav.password = pw;
        }
    }
    if let Ok(Some(pp)) = webdav_passphrase_store().load() {
        if !pp.is_empty() {
            settings.webdav.sync_passphrase = pp;
        }
    }
    settings
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::Settings;
    use std::sync::Mutex;

    /// 内存实现（可注入故障/静默丢弃/统计写入次数）
    struct MemStore {
        value: Mutex<Option<String>>,
        fail: bool,
        volatile: bool,
        save_calls: Mutex<usize>,
    }

    impl MemStore {
        fn new() -> Self {
            MemStore {
                value: Mutex::new(None),
                fail: false,
                volatile: false,
                save_calls: Mutex::new(0),
            }
        }
        fn failing() -> Self {
            MemStore {
                value: Mutex::new(None),
                fail: true,
                volatile: false,
                save_calls: Mutex::new(0),
            }
        }
        /// 模拟「写入返回 Ok(()) 但读不回来」的伪成功存储（类似无持久化的 mock store）
        fn volatile() -> Self {
            MemStore {
                value: Mutex::new(None),
                fail: false,
                volatile: true,
                save_calls: Mutex::new(0),
            }
        }
    }

    impl ApiKeyStore for MemStore {
        fn save(&self, key: &str) -> Result<(), String> {
            *self.save_calls.lock().unwrap() += 1;
            if self.fail {
                return Err("unavailable".to_string());
            }
            if !self.volatile {
                *self.value.lock().unwrap() = Some(key.to_string());
            }
            Ok(())
        }
        fn load(&self) -> Result<Option<String>, String> {
            if self.fail {
                return Err("unavailable".to_string());
            }
            Ok(self.value.lock().unwrap().clone())
        }
        fn delete(&self) -> Result<(), String> {
            if self.fail {
                return Err("unavailable".to_string());
            }
            *self.value.lock().unwrap() = None;
            Ok(())
        }
    }

    fn settings_with_key(key: &str) -> Settings {
        Settings {
            ai_api_key: key.to_string(),
            ..Settings::default()
        }
    }

    #[test]
    fn test_stash_saves_to_keychain_and_clears_field() {
        let store = MemStore::new();
        let stashed = stash_api_key(settings_with_key("sk-123"), &store);
        assert!(stashed.ai_api_key.is_empty(), "持久化的 key 字段应清空");
        assert_eq!(store.load().unwrap(), Some("sk-123".to_string()));
    }

    #[test]
    fn test_stash_falls_back_to_plaintext_when_unavailable() {
        let store = MemStore::failing();
        let stashed = stash_api_key(settings_with_key("sk-123"), &store);
        assert_eq!(stashed.ai_api_key, "sk-123", "钥匙串不可用时应保留明文");
    }

    #[test]
    fn test_stash_empty_key_deletes_existing() {
        let store = MemStore::new();
        store.save("sk-old").unwrap();
        let stashed = stash_api_key(settings_with_key(""), &store);
        assert!(stashed.ai_api_key.is_empty());
        assert_eq!(store.load().unwrap(), None, "清空 key 应删除钥匙串旧值");
    }

    #[test]
    fn test_attach_prefers_keychain_value() {
        let store = MemStore::new();
        store.save("sk-from-keychain").unwrap();
        let mut s = settings_with_key("sk-legacy-plaintext");
        s = attach_api_key(s, &store);
        assert_eq!(s.ai_api_key, "sk-from-keychain");
    }

    #[test]
    fn test_attach_keeps_plaintext_when_keychain_empty() {
        let store = MemStore::new();
        let s = attach_api_key(settings_with_key("sk-legacy"), &store);
        assert_eq!(s.ai_api_key, "sk-legacy");
    }

    #[test]
    fn test_migrate_moves_plaintext_into_keychain() {
        let store = MemStore::new();
        let mut data = crate::models::AppData::default();
        data.settings.ai_api_key = "sk-legacy".to_string();
        assert!(migrate_plaintext_key(&mut data, &store));
        assert!(data.settings.ai_api_key.is_empty());
        assert_eq!(store.load().unwrap(), Some("sk-legacy".to_string()));
    }

    #[test]
    fn test_migrate_noop_when_unavailable_or_empty() {
        let mut data = crate::models::AppData::default();
        data.settings.ai_api_key = "sk-legacy".to_string();
        assert!(!migrate_plaintext_key(&mut data, &MemStore::failing()));
        assert_eq!(data.settings.ai_api_key, "sk-legacy");

        data.settings.ai_api_key = String::new();
        assert!(!migrate_plaintext_key(&mut data, &MemStore::new()));
    }

    #[test]
    fn test_stash_keeps_plaintext_when_store_is_volatile() {
        let store = MemStore::volatile();
        let stashed = stash_api_key(settings_with_key("sk-volatile"), &store);
        assert_eq!(
            stashed.ai_api_key, "sk-volatile",
            "钥匙串写入后回读校验失败时不得清空 data.json 明文"
        );
    }

    #[test]
    fn test_stash_skips_redundant_write_when_key_unchanged() {
        let store = MemStore::new();
        store.save("sk-same").unwrap();
        assert_eq!(*store.save_calls.lock().unwrap(), 1);

        let stashed = stash_api_key(settings_with_key("sk-same"), &store);
        assert!(stashed.ai_api_key.is_empty());
        assert_eq!(
            *store.save_calls.lock().unwrap(),
            1,
            "相同 key 不应重复写钥匙串"
        );
    }
}
