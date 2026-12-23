//! On-disk sprint JSON schema.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub(super) struct StoredSprint {
    pub id: String,
    pub scope_kind: String,
    pub project_id: Option<String>,
    pub name: String,
    pub goal: String,
    pub start_date_unix_ms: i64,
    pub end_date_unix_ms: Option<i64>,
    pub status: String,
    pub linked_card_links: Vec<String>,
    pub linked_project_ids: Vec<String>,
    pub created_at_unix_ms: i64,
    pub updated_at_unix_ms: i64,
}
