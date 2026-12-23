//! Query.

pub struct GetSprintQuery {
    pub scope_kind: String,
    pub project_id: Option<String>,
    pub sprint_id: String,
}
