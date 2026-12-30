//! Document of a conversation.

use domain::{KnowledgeSource, MemoryKind, RecalledPiece};
use serde::{Deserialize, Serialize};

use super::stored_attachment::StoredAttachment;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StoredAgentSessionMessage {
    pub role: String,
    pub content: String,
    pub created_at_unix_ms: i64,
    /// Conversations from before the runs were kept have none.
    #[serde(default)]
    pub run_id: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub attachments: Vec<StoredAttachment>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub recalled: Vec<StoredRecalledPiece>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StoredRecalledPiece {
    pub source: String,
    pub place: String,
    pub heading: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub kind: Option<String>,
    pub text: String,
}

impl From<&RecalledPiece> for StoredRecalledPiece {
    fn from(own: &RecalledPiece) -> Self {
        Self {
            source: own.source.as_str().to_owned(),
            place: own.place.clone(),
            heading: own.heading.clone(),
            kind: own.kind.map(|kind| kind.as_str().to_owned()),
            text: own.text.clone(),
        }
    }
}

impl StoredRecalledPiece {
    /// None for one of a newer version.
    pub fn read(self) -> Option<RecalledPiece> {
        Some(RecalledPiece {
            source: KnowledgeSource::parse(&self.source).ok()?,
            place: self.place,
            heading: self.heading,
            kind: self.kind.and_then(|own| MemoryKind::parse(&own).ok()),
            text: self.text,
        })
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StoredSessionCopy {
    pub folder: String,
    pub branch: String,
    pub base_sha: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StoredCliSession {
    pub provider_slug: String,
    pub id: String,
    pub known_messages: usize,
    pub cost_micro_usd: u64,
    pub sums_up: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StoredAgentSession {
    pub id: String,
    pub project_id: String,
    pub title: String,
    pub provider_slug: String,
    #[serde(default = "asks_first")]
    pub permission_ceiling: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub model_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reasoning_effort: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub copy: Option<StoredSessionCopy>,
    pub status: String,
    pub messages: Vec<StoredAgentSessionMessage>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub cli_sessions: Vec<StoredCliSession>,
    pub created_at_unix_ms: i64,
    pub updated_at_unix_ms: i64,
}

/// How every conversation worked before a person could choose.
fn asks_first() -> String {
    domain::PermissionCeiling::ApprovalRequired.as_str().to_owned()
}
