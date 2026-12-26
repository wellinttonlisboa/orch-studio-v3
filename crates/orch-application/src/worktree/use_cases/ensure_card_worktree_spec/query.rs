//! Query input.

/// Ensures a lazy worktree spec exists for a card.
pub struct EnsureCardWorktreeSpecQuery {
    /// Project identifier.
    pub project_id: String,
    /// Board card identifier.
    pub card_id: String,
    /// Optional per-card base branch override.
    pub base_branch_override: Option<String>,
    /// Optional reason for a base-branch override.
    pub override_reason: Option<String>,
}
