//! Input for creating a lazy [`super::CardWorktreeSpec`].

use super::CardWorktreeSpec;
use super::error::WorktreeError;
use crate::board::CardId;
use crate::git::GitBranchName;

/// Fields required to create an unmaterialized card worktree spec.
pub struct LazyCardWorktreeSpecInput {
    /// Owning card identifier.
    pub card_id: CardId,
    /// Default remote name (e.g. `origin`).
    pub base_remote: String,
    /// Integration branch for the worktree.
    pub base_branch: GitBranchName,
    /// Feature branch name to create on materialization.
    pub branch_name: GitBranchName,
    /// Repo-relative worktree directory.
    pub worktree_relative_path: String,
    /// Whether the base branch came from project policy.
    pub base_from_policy: bool,
    /// Optional reason when the base was overridden.
    pub override_reason: Option<String>,
}

impl LazyCardWorktreeSpecInput {
    /// Creates a lazy (unmaterialized) spec.
    pub fn into_spec(self) -> Result<CardWorktreeSpec, WorktreeError> {
        let worktree_path = self.worktree_relative_path;
        if worktree_path.trim().is_empty() {
            return Err(WorktreeError::InvalidPath(worktree_path));
        }
        Ok(CardWorktreeSpec::from_lazy_parts(
            self.card_id,
            self.base_remote,
            self.base_branch,
            self.branch_name,
            worktree_path,
            self.base_from_policy,
            self.override_reason,
        ))
    }
}
