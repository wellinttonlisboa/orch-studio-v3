//! Inbound query.

/// Input for the use case.
pub struct RemoveCardWorktreeQuery {
    /// `project_id` field.
    pub project_id: String,
    /// `card_id` field.
    pub card_id: String,
    /// `force` field.
    pub force: bool,
}
