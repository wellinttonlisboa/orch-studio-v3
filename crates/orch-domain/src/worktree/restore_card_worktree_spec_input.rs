//! Input for restoring a persisted [`super::CardWorktreeSpec`].

use super::CardWorktreeSpec;
use super::error::WorktreeError;
use crate::board::CardId;
use crate::git::GitBranchName;

/// Fields loaded from persistence for a card worktree spec.
pub struct RestoreCardWorktreeSpecInput {
    /// Owning card identifier.
    pub card_id: CardId,
    /// Default remote name.
    pub base_remote: String,
    /// Integration branch.
    pub base_branch: GitBranchName,
    /// Resolved base commit SHA.
    pub base_sha: String,
    /// Feature branch name.
    pub branch_name: GitBranchName,
    /// Repo-relative worktree path.
    pub worktree_path: String,
    /// Whether the worktree exists on disk.
    pub materialized: bool,
    /// Whether the base branch came from project policy.
    pub base_from_policy: bool,
    /// Optional override reason.
    pub override_reason: Option<String>,
}

impl RestoreCardWorktreeSpecInput {
    /// Rehydrates a stored spec.
    pub fn into_spec(self) -> Result<CardWorktreeSpec, WorktreeError> {
        if self.worktree_path.trim().is_empty() {
            return Err(WorktreeError::InvalidPath(self.worktree_path));
        }
        Ok(CardWorktreeSpec::from_restore_input(self))
    }
}
