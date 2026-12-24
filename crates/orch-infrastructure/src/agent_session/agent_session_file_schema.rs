//! JSON schema for `.orch-v3/sessions/*.json`.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StoredAgentSessionMessage {
    pub role: String,
    pub content: String,
    pub created_at_unix_ms: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StoredAgentSession {
    pub id: String,
    pub project_id: String,
    pub title: String,
    pub provider_slug: String,
    pub status: String,
    pub messages: Vec<StoredAgentSessionMessage>,
    pub created_at_unix_ms: i64,
    pub updated_at_unix_ms: i64,
}
