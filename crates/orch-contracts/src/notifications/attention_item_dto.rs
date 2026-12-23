use orch_domain::AttentionItem;
use serde::{Deserialize, Serialize};
use specta::Type;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Type)]
pub struct AttentionItemDto {
    pub id: String,
    pub project_id: String,
    pub card_id: Option<String>,
    pub kind: String,
    pub title: String,
    pub created_at_unix_ms: i64,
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
