//! 轻量剪贴板历史条目模型（纯文本/代码片段）

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct ClipboardEntry {
    pub id: String,
    pub text: String,
    #[serde(rename = "sourceApp", default, skip_serializing_if = "Option::is_none")]
    pub source_app: Option<String>,
    #[serde(default)]
    pub pinned: bool,
    #[serde(rename = "usageCount", default)]
    pub usage_count: u32,
    #[serde(rename = "createdAt")]
    pub created_at: DateTime<Utc>,
    #[serde(rename = "updatedAt")]
    pub updated_at: DateTime<Utc>,
}

impl Default for ClipboardEntry {
    fn default() -> Self {
        let now = Utc::now();
        Self {
            id: Uuid::new_v4().to_string(),
            text: String::new(),
            source_app: None,
            pinned: false,
            usage_count: 0,
            created_at: now,
            updated_at: now,
        }
    }
}
