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

fn default_translate_hotkey() -> String {
    "Ctrl+Alt+T".to_string()
}

fn default_markdown_clean_hotkey() -> String {
    "Ctrl+Shift+M".to_string()
}

fn default_ocr_hotkey() -> String {
    "Ctrl+Shift+Q".to_string()
}

fn default_translate_target_lang() -> String {
    "auto".to_string()
}

fn default_screenshot_action() -> String {
    "translate".to_string()
}

fn default_popup_placement() -> String {
    "remember".to_string()
}

fn default_true() -> bool {
    true
}

/// 设置模型（容器级 default：data.json 缺任何字段或含已移除旧字段时均可平滑兼容，
/// 避免个别字段变化导致整个文件解析失败、主备双双被隔离重置）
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
    /// AI API Key（运行时由钥匙串附加，data.json 不落明文）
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
    /// 划词翻译全局快捷键
    #[serde(rename = "translateHotkey", default = "default_translate_hotkey")]
    pub translate_hotkey: String,
    /// 一键去除剪贴板 Markdown 快捷键
    #[serde(
        rename = "markdownCleanHotkey",
        default = "default_markdown_clean_hotkey"
    )]
    pub markdown_clean_hotkey: String,
    /// 拉框截图 OCR / 截图翻译快捷键
    #[serde(rename = "ocrHotkey", default = "default_ocr_hotkey")]
    pub ocr_hotkey: String,
    /// 快捷翻译默认目标语言（auto / zh-CN / zh-TW / en / ja / ko）
    #[serde(
        rename = "translateTargetLang",
        default = "default_translate_target_lang"
    )]
    pub translate_target_lang: String,
    /// 截图默认动作（translate / ocr）
    #[serde(
        rename = "screenshotDefaultAction",
        default = "default_screenshot_action"
    )]
    pub screenshot_default_action: String,
    /// 截图识别/翻译是否使用多模态视觉模型直出
    #[serde(rename = "visionOcrEnabled", default)]
    pub vision_ocr_enabled: bool,
    /// 视觉模型名（留空则沿用 ai_model）
    #[serde(rename = "visionModel", default)]
    pub vision_model: String,
    /// 窗口唤起定位策略：remember / center / cursor
    #[serde(rename = "popupPlacement", default = "default_popup_placement")]
    pub popup_placement: String,
    /// AI 请求前可逆隐私脱敏开关
    #[serde(rename = "aiPrivacyScrub", default = "default_true")]
    pub ai_privacy_scrub: bool,
    /// 轻量文本剪贴板监听开关
    #[serde(rename = "clipboardMonitorEnabled", default = "default_true")]
    pub clipboard_monitor_enabled: bool,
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
            optimize_hotkey: default_optimize_hotkey(),
            optimize_thinking: false,
            clipboard_optimize_hotkey: default_clipboard_optimize_hotkey(),
            optimize_preview: false,
            nm_enabled: false,
            extension_id: String::new(),
            translate_hotkey: default_translate_hotkey(),
            markdown_clean_hotkey: default_markdown_clean_hotkey(),
            ocr_hotkey: default_ocr_hotkey(),
            translate_target_lang: default_translate_target_lang(),
            screenshot_default_action: default_screenshot_action(),
            vision_ocr_enabled: false,
            vision_model: String::new(),
            popup_placement: default_popup_placement(),
            ai_privacy_scrub: true,
            clipboard_monitor_enabled: true,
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
        assert_eq!(settings.translate_hotkey, "Ctrl+Alt+T");
        assert_eq!(settings.markdown_clean_hotkey, "Ctrl+Shift+M");
        assert_eq!(settings.ocr_hotkey, "Ctrl+Shift+Q");
        assert_eq!(settings.translate_target_lang, "auto");
        assert_eq!(settings.screenshot_default_action, "translate");
        assert!(!settings.vision_ocr_enabled);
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
        assert!(deserialized.window_position.is_none());
        assert_eq!(deserialized.search_debounce, settings.search_debounce);
        assert_eq!(deserialized.max_results, settings.max_results);
        assert_eq!(deserialized.auto_hide, settings.auto_hide);
        assert_eq!(deserialized.launch_at_login, settings.launch_at_login);
    }

    #[test]
    fn test_settings_camel_case() {
        let settings = Settings::default();
        let json = serde_json::to_string(&settings).unwrap();
        assert!(json.contains("\"globalHotkey\""));
        assert!(json.contains("\"translateHotkey\""));
        assert!(json.contains("\"markdownCleanHotkey\""));
        assert!(json.contains("\"visionOcrEnabled\""));
    }

    #[test]
    fn test_settings_ai_fields_serde() {
        let settings = Settings::default();
        assert_eq!(settings.ai_base_url, "https://api.deepseek.com");
        assert_eq!(settings.ai_model, DEFAULT_AI_MODEL);
        assert!(settings.ai_api_key.is_empty());
        assert_eq!(settings.optimize_hotkey, "Ctrl+Alt+O");
        assert!(!settings.optimize_thinking);
        assert_eq!(settings.clipboard_optimize_hotkey, "Ctrl+Shift+B");
        assert!(settings.optimize_template.is_empty());
    }

    #[test]
    fn test_settings_v210_legacy_json_deserializes_cleanly() {
        let legacy_json = r#"{
            "globalHotkey": "Alt+Space",
            "theme": "dark",
            "language": "zh-CN",
            "windowOpacity": 0.9,
            "windowPosition": { "x": 100, "y": 200 },
            "searchDebounce": 250,
            "maxResults": 8,
            "autoHide": true,
            "launchAtLogin": false,
            "toolboxHotkey": "Ctrl+Shift+X",
            "pasteQueueHotkey": "Ctrl+Shift+G",
            "capsuleEnabled": true,
            "appPasteRules": [{ "id": "r1", "appPattern": "wt.exe" }],
            "webdav": { "enabled": true, "url": "https://dav.example.com" }
        }"#;
        let settings: Settings = serde_json::from_str(legacy_json).unwrap();
        assert_eq!(settings.theme, "dark");
        assert_eq!(settings.max_results, 8);
        assert_eq!(settings.translate_hotkey, "Ctrl+Alt+T");
        assert_eq!(settings.markdown_clean_hotkey, "Ctrl+Shift+M");
        assert_eq!(settings.popup_placement, "remember");
        assert_eq!(settings.translate_target_lang, "auto");
        assert_eq!(settings.screenshot_default_action, "translate");
    }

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
