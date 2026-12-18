//! 设置模型

use serde::{Deserialize, Serialize};

/// 窗口位置
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Position {
    pub x: i32,
    pub y: i32,
}

/// 默认 AI Base URL (OpenAI 兼容协议)
pub const DEFAULT_AI_BASE_URL: &str = "https://api.deepseek.com";

/// 默认 AI 模型
pub const DEFAULT_AI_MODEL: &str = "deepseek-flash";

// 优化指令模板的默认正文不再由 Rust 持有（历史上曾在此维护一份 52 行的副本，
// 与 shared/types.ts 中的版本需要手工同步）。Rust 仅持久化用户自定义值：
// 空串 = 使用内置默认模板，前端 shared/ai.ts 在 optimizeText 时回退到
// shared/types.ts 的 DEFAULT_OPTIMIZE_TEMPLATE（唯一数据源）。

fn default_ai_base_url() -> String {
    DEFAULT_AI_BASE_URL.to_string()
}

fn default_ai_model() -> String {
    DEFAULT_AI_MODEL.to_string()
}

fn default_optimize_template() -> String {
    // 空串 = 使用前端内置默认模板（shared/types.ts 的 DEFAULT_OPTIMIZE_TEMPLATE）
    String::new()
}

fn default_optimize_hotkey() -> String {
    "Ctrl+Alt+O".to_string()
}

fn default_clipboard_optimize_hotkey() -> String {
    "Ctrl+Shift+B".to_string()
}

fn default_toolbox_hotkey() -> String {
    "Ctrl+Shift+X".to_string()
}

fn default_ocr_hotkey() -> String {
    "Ctrl+Shift+Q".to_string()
}

fn default_paste_queue_hotkey() -> String {
    "Ctrl+Shift+G".to_string()
}

fn default_popup_placement() -> String {
    "remember".to_string()
}

fn default_true() -> bool {
    true
}

/// 分应用粘贴定制规则
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct AppPasteRule {
    pub id: String,
    #[serde(rename = "appPattern")]
    pub app_pattern: String,
    #[serde(rename = "shortcutMode", default = "default_rule_shortcut")]
    pub shortcut_mode: String,
    #[serde(rename = "formatMode", default = "default_rule_format")]
    pub format_mode: String,
    #[serde(rename = "delayMs", default = "default_rule_delay")]
    pub delay_ms: u64,
}

fn default_rule_shortcut() -> String {
    "auto".to_string()
}

fn default_rule_format() -> String {
    "follow".to_string()
}

fn default_rule_delay() -> u64 {
    500
}

/// 端到端加密 WebDAV 同步配置
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct WebDavSettings {
    pub enabled: bool,
    pub url: String,
    pub username: String,
    /// 运行时由钥匙串填充；data.json 落盘时剥离为空
    pub password: String,
    #[serde(rename = "syncPassphrase")]
    pub sync_passphrase: String,
    #[serde(rename = "lastSyncAt", default)]
    pub last_sync_at: Option<String>,
    #[serde(rename = "lastSyncStatus", default)]
    pub last_sync_status: Option<String>,
}

/// 设置模型（容器级 default：data.json 缺任何字段时取 Default 的对应值，
/// 避免个别字段缺失导致整个文件解析失败、主备双双被隔离重置）
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    #[serde(rename = "globalHotkey")]
    pub global_hotkey: String,
    pub theme: String,
    pub language: String,
    #[serde(rename = "windowOpacity")]
    pub window_opacity: f32,
    #[serde(rename = "windowPosition")]
    pub window_position: Option<Position>,
    #[serde(rename = "searchDebounce")]
    pub search_debounce: u32,
    #[serde(rename = "maxResults")]
    pub max_results: u32,
    #[serde(rename = "autoHide")]
    pub auto_hide: bool,
    #[serde(rename = "launchAtLogin")]
    pub launch_at_login: bool,
    /// AI 服务地址（OpenAI 兼容 Chat Completions）
    #[serde(rename = "aiBaseUrl", default = "default_ai_base_url")]
    pub ai_base_url: String,
    /// AI API Key
    #[serde(rename = "aiApiKey", default)]
    pub ai_api_key: String,
    /// AI 模型名
    #[serde(rename = "aiModel", default = "default_ai_model")]
    pub ai_model: String,
    /// 优化指令模板（system prompt）
    #[serde(rename = "optimizeTemplate", default = "default_optimize_template")]
    pub optimize_template: String,
    /// 触发 AI 优化的全局快捷键
    #[serde(rename = "optimizeHotkey", default = "default_optimize_hotkey")]
    pub optimize_hotkey: String,
    /// 推理模式（深度思考）：开启更慢但质量更高，默认关闭
    #[serde(rename = "optimizeThinking", default)]
    pub optimize_thinking: bool,
    /// 剪贴板优化快捷键：优化剪贴板内容并写回剪贴板（不模拟按键）
    #[serde(
        rename = "clipboardOptimizeHotkey",
        default = "default_clipboard_optimize_hotkey"
    )]
    pub clipboard_optimize_hotkey: String,
    /// 优化结果预览确认：开启后优化完成先展示结果，用户确认后再替换
    #[serde(rename = "optimizePreview", default)]
    pub optimize_preview: bool,
    /// 浏览器扩展数据同步（Native Messaging）：是否已启用注册
    #[serde(rename = "nmEnabled", default)]
    pub nm_enabled: bool,
    /// 绑定的浏览器扩展 ID（chrome-extension://<ID>/）
    #[serde(rename = "extensionId", default)]
    pub extension_id: String,
    /// 独立本地文本工具箱快捷键
    #[serde(rename = "toolboxHotkey", default = "default_toolbox_hotkey")]
    pub toolbox_hotkey: String,
    /// 剪贴板图片 OCR 提取快捷键
    #[serde(rename = "ocrHotkey", default = "default_ocr_hotkey")]
    pub ocr_hotkey: String,
    /// 顺序粘贴队列下一条快捷键
    #[serde(rename = "pasteQueueHotkey", default = "default_paste_queue_hotkey")]
    pub paste_queue_hotkey: String,
    /// 窗口唤起定位策略：remember / center / edge / cursor / caret
    #[serde(rename = "popupPlacement", default = "default_popup_placement")]
    pub popup_placement: String,
    /// 失焦隐藏时收拢为屏幕边缘悬浮胶囊
    #[serde(rename = "capsuleEnabled", default)]
    pub capsule_enabled: bool,
    /// AI 优化请求前可逆隐私脱敏开关
    #[serde(rename = "aiPrivacyScrub", default = "default_true")]
    pub ai_privacy_scrub: bool,
    /// 轻量文本剪贴板监听开关
    #[serde(rename = "clipboardMonitorEnabled", default = "default_true")]
    pub clipboard_monitor_enabled: bool,
    /// 分应用粘贴适配规则列表
    #[serde(rename = "appPasteRules", default)]
    pub app_paste_rules: Vec<AppPasteRule>,
    /// 端到端加密 WebDAV 同步配置
    #[serde(default)]
    pub webdav: WebDavSettings,
}

impl Default for Settings {
    fn default() -> Self {
        Settings {
            global_hotkey: "Alt+Space".to_string(),
            theme: "system".to_string(),
            language: "zh-CN".to_string(),
            window_opacity: 0.95,
            window_position: None,
            search_debounce: 300,
            max_results: 6,
            auto_hide: true,
            launch_at_login: false,
            ai_base_url: DEFAULT_AI_BASE_URL.to_string(),
            ai_api_key: String::new(),
            ai_model: DEFAULT_AI_MODEL.to_string(),
            optimize_template: String::new(),
            optimize_hotkey: "Ctrl+Alt+O".to_string(),
            optimize_thinking: false,
            clipboard_optimize_hotkey: "Ctrl+Shift+B".to_string(),
            optimize_preview: false,
            nm_enabled: false,
            extension_id: String::new(),
            toolbox_hotkey: default_toolbox_hotkey(),
            ocr_hotkey: default_ocr_hotkey(),
            paste_queue_hotkey: default_paste_queue_hotkey(),
            popup_placement: default_popup_placement(),
            capsule_enabled: false,
            ai_privacy_scrub: true,
            clipboard_monitor_enabled: true,
            app_paste_rules: Vec::new(),
            webdav: WebDavSettings::default(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_default_settings() {
        let settings = Settings::default();
        assert_eq!(settings.global_hotkey, "Alt+Space");
        assert_eq!(settings.theme, "system");
        assert_eq!(settings.language, "zh-CN");
        assert!((settings.window_opacity - 0.95).abs() < f32::EPSILON);
        assert!(settings.window_position.is_none());
        assert_eq!(settings.search_debounce, 300);
        assert_eq!(settings.max_results, 6);
        assert!(settings.auto_hide);
        assert!(!settings.launch_at_login);
    }

    #[test]
    fn test_settings_serde_roundtrip() {
        let settings = Settings::default();
        let json = serde_json::to_string(&settings).unwrap();
        let deserialized: Settings = serde_json::from_str(&json).unwrap();
        assert_eq!(deserialized.global_hotkey, settings.global_hotkey);
        assert_eq!(deserialized.theme, settings.theme);
        assert_eq!(deserialized.language, settings.language);
        assert!((deserialized.window_opacity - settings.window_opacity).abs() < f32::EPSILON);
        assert!(
            deserialized.window_position.is_none(),
            "window_position should still be None"
        );
        assert_eq!(deserialized.search_debounce, settings.search_debounce);
        assert_eq!(deserialized.max_results, settings.max_results);
        assert_eq!(deserialized.auto_hide, settings.auto_hide);
        assert_eq!(deserialized.launch_at_login, settings.launch_at_login);
    }

    #[test]
    fn test_settings_camel_case() {
        let settings = Settings::default();
        let json = serde_json::to_string(&settings).unwrap();
        assert!(
            json.contains("\"globalHotkey\""),
            "global_hotkey should serialize as globalHotkey"
        );
    }

    #[test]
    fn test_settings_ai_fields_serde() {
        let settings = Settings::default();
        assert_eq!(settings.ai_base_url, "https://api.deepseek.com");
        assert_eq!(settings.ai_model, DEFAULT_AI_MODEL);
        assert!(settings.ai_api_key.is_empty());
        assert_eq!(settings.optimize_hotkey, "Ctrl+Alt+O");
        assert!(!settings.optimize_thinking, "推理模式默认关闭");
        assert_eq!(settings.clipboard_optimize_hotkey, "Ctrl+Shift+B");
        // 默认模板为空串：实际模板正文由前端 shared/types.ts 单一来源提供
        assert!(settings.optimize_template.is_empty());
    }

    /// 旧版本 data.json（无 AI 字段）反序列化时应使用默认值
    #[test]
    fn test_settings_backward_compatible_deserialization() {
        let legacy_json = r#"{
            "globalHotkey": "Alt+Space",
            "theme": "system",
            "language": "zh-CN",
            "windowOpacity": 0.95,
            "windowPosition": null,
            "windowSize": { "width": 600, "height": 400 },
            "searchDebounce": 300,
            "maxResults": 6,
            "autoHide": true,
            "launchAtLogin": false
        }"#;
        let settings: Settings = serde_json::from_str(legacy_json).unwrap();
        assert_eq!(settings.ai_base_url, DEFAULT_AI_BASE_URL);
        assert_eq!(settings.ai_model, DEFAULT_AI_MODEL);
        assert!(settings.ai_api_key.is_empty());
        assert_eq!(settings.optimize_hotkey, "Ctrl+Alt+O");
        assert!(settings.optimize_template.is_empty());
    }

    /// 字段大面积缺失（手写/半截文件）也不得解析失败：逐字段回退 Default
    #[test]
    fn test_settings_empty_json_uses_defaults() {
        let settings: Settings = serde_json::from_str("{}").unwrap();
        let default = Settings::default();
        assert_eq!(settings.global_hotkey, default.global_hotkey);
        assert_eq!(settings.theme, default.theme);
        assert_eq!(settings.max_results, default.max_results);
        assert_eq!(settings.search_debounce, default.search_debounce);
        assert_eq!(settings.window_opacity, default.window_opacity);
        assert!(settings.auto_hide);
    }
}
