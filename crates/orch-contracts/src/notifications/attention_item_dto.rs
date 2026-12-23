//! Attention feed row on the wire.

use orch_domain::AttentionItem;
use serde::{Deserialize, Serialize};
use specta::Type;

/// Cross-project “needs you” item.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct AttentionItemDto {
    /// Stable feed row id.
    pub id: String,
    /// Project scope.
    pub project_id: String,
    /// Related card when applicable.
    pub card_id: Option<String>,
    /// Attention kind token.
    pub kind: String,
    /// Short title for UI.
    pub title: String,
    /// Created at (Unix ms).
    pub created_at_unix_ms: i64,
    /// Acknowledged at (Unix ms), when dismissed.
    pub acknowledged_at_unix_ms: Option<i64>,
}

impl From<AttentionItem> for AttentionItemDto {
    fn from(value: AttentionItem) -> Self {
        Self {
            id: value.id().as_str().to_owned(),
            project_id: value.project_id().as_str().to_owned(),
            card_id: value.card_id().map(|id| id.as_str().to_owned()),
            kind: value.kind().as_str().to_owned(),
            title: value.title().to_owned(),
            created_at_unix_ms: value.created_at_unix_ms(),
            acknowledged_at_unix_ms: value.acknowledged_at_unix_ms(),
        }
    }
}
