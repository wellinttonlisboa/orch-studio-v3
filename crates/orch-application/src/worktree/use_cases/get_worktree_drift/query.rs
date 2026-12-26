//! Query input for the use case.
/// Computes drift between a card branch and its integration base.
pub struct GetWorktreeDriftQuery {
    /// Project identifier.
    pub project_id: String,
    /// Board card identifier.
    pub card_id: String,
}
