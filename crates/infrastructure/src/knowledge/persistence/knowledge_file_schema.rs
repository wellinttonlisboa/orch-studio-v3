use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub(super) struct StoredAdr {
    pub id: String,
    pub title: String,
    pub context: String,
    pub decision: String,
    pub consequences: String,
    pub status: String,
    pub created_at_unix_ms: i64,
    pub updated_at_unix_ms: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub(super) struct StoredRule {
    pub id: String,
    pub name: String,
    pub description: String,
    pub severity: String,
    pub scope: String,
    pub pattern: String,
    pub created_at_unix_ms: i64,
    pub updated_at_unix_ms: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub(super) struct StoredMemory {
    pub id: String,
    pub kind: String,
    /// Older ones have a title and a content instead.
    #[serde(default)]
    pub text: String,
    #[serde(default, skip_serializing)]
    pub title: String,
    #[serde(default, skip_serializing)]
    pub content: String,
    /// Card or conversation where an agent learned it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub origin: Option<String>,
    pub created_at_unix_ms: i64,
    pub updated_at_unix_ms: i64,
}
