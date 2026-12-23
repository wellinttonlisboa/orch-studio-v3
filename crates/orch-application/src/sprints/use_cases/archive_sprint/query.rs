//! Query.

pub struct ArchiveSprintQuery {
    pub scope_kind: String,
    pub project_id: Option<String>,
    pub sprint_id: String,
}
