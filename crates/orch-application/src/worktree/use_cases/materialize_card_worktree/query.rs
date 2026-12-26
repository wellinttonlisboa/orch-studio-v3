//! Query input.

/// Creates the on-disk git worktree for a card.
pub struct MaterializeCardWorktreeQuery {
    /// Project identifier.
    pub project_id: String,
    /// Board card identifier.
    pub card_id: String,
}
