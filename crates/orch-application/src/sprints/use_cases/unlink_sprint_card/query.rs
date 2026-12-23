//! Query input.

/// Unlinks a board card from a sprint.
pub struct UnlinkSprintCardQuery {
    /// `"global"` or `"project"`.
    pub scope_kind: String,
    /// Required when `scope_kind` is `"project"`.
    pub project_id: Option<String>,
    /// Sprint id slug.
    pub sprint_id: String,
    /// Project that owns the board card.
    pub card_project_id: String,
    /// Board card id slug.
    pub card_id: String,
}
