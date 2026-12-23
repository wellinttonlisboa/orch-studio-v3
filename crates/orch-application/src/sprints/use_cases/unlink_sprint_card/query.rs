//! Query.

pub struct UnlinkSprintCardQuery {
    pub scope_kind: String,
    pub project_id: Option<String>,
    pub sprint_id: String,
    pub card_project_id: String,
    pub card_id: String,
}
