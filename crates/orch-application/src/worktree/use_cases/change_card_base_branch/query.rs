//! Query input for the use case.

/// Applies a new integration base branch to a card worktree spec.
pub struct ChangeCardBaseBranchQuery {
    /// Project identifier.
    pub project_id: String,
    /// Board card identifier.
    pub card_id: String,
    /// Target integration branch name.
    pub new_base_branch: String,
    /// Optional reason for a base-branch override.
    pub override_reason: Option<String>,
}
