//! Query input.

/// Loads the persisted worktree spec for a card.
pub struct GetCardWorktreeSpecQuery {
    /// Project identifier.
    pub project_id: String,
    /// Board card identifier.
    pub card_id: String,
}
