//! Flow JSON schema (infrastructure only).

use serde::{Deserialize, Serialize};

#[derive(Debug, Deserialize, Serialize)]
pub(super) struct StoredApproval {
    pub(super) id: String,
    pub(super) card_id: String,
    pub(super) scope_token: String,
    pub(super) scope_label: String,
    pub(super) status: String,
    pub(super) required: bool,
    pub(super) requested_by: String,
    pub(super) decided_by: Option<String>,
    pub(super) rationale: Option<String>,
    pub(super) created_at_unix_ms: i64,
    pub(super) updated_at_unix_ms: i64,
}

#[derive(Debug, Deserialize, Serialize)]
pub(super) struct StoredQuestionChoice {
    pub(super) id: String,
    pub(super) label: String,
}

#[derive(Debug, Deserialize, Serialize)]
pub(super) struct StoredQuestion {
    pub(super) id: String,
    pub(super) card_id: String,
    pub(super) prompt: String,
    pub(super) choices: Vec<StoredQuestionChoice>,
    pub(super) answer: Option<String>,
    pub(super) blocking: bool,
    pub(super) status: String,
    pub(super) created_at_unix_ms: i64,
    pub(super) updated_at_unix_ms: i64,
}
