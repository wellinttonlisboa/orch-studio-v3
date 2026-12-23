//! Query.

pub struct UpdateSprintQuery {
    pub scope_kind: String,
    pub project_id: Option<String>,
    pub sprint_id: String,
    pub name: String,
    pub goal: String,
    pub start_date_unix_ms: i64,
    pub end_date_unix_ms: Option<i64>,
    pub status: Option<String>,
}
