//! Query input.
#![allow(missing_docs)]

/// Ensures a lazy worktree spec exists for a card.
pub struct EnsureCardWorktreeSpecQuery {
    /// Use-case field `project_id`.
    pub project_id: String,
    /// Use-case field `card_id`.
    pub card_id: String,
    /// Use-case field `base_branch_override`.
    pub base_branch_override: Option<String>,
    /// Use-case field `override_reason`.
    pub override_reason: Option<String>,
}
