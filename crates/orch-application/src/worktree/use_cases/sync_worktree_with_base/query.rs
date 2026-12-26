//! Query input for the use case.
/// Rebases or merges a card branch onto its integration base.
pub struct SyncWorktreeWithBaseQuery {
    /// Project identifier.
    pub project_id: String,
    /// Board card identifier.
    pub card_id: String,
    /// `rebase` or `merge`.
    pub mode: String,
}
