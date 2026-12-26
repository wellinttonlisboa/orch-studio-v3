//! [`CardWorktreeSpec`] — layer-2 worktree intent and materialization state.

use super::error::WorktreeError;
use crate::board::CardId;
use crate::git::GitBranchName;

/// Resolved git worktree plan for a card (lazy until implementation).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CardWorktreeSpec {
    card_id: CardId,
    base_remote: String,
    base_branch: GitBranchName,
    base_sha: String,
    branch_name: GitBranchName,
    worktree_path: String,
    materialized: bool,
    base_from_policy: bool,
    override_reason: Option<String>,
}

impl CardWorktreeSpec {
    /// Creates a lazy (unmaterialized) spec.
    #[allow(clippy::too_many_arguments)]
    /// `lazy` accessor.
    pub fn lazy(
        card_id: CardId,
        base_remote: impl Into<String>,
        base_branch: GitBranchName,
        branch_name: GitBranchName,
        worktree_relative_path: impl Into<String>,
        base_from_policy: bool,
        override_reason: Option<String>,
    ) -> Result<Self, WorktreeError> {
        let worktree_path = worktree_relative_path.into();
        if worktree_path.trim().is_empty() {
            return Err(WorktreeError::InvalidPath(worktree_path));
        }
        Ok(Self {
            card_id,
            base_remote: base_remote.into(),
            base_branch,
            base_sha: String::new(),
            branch_name,
            worktree_path,
            materialized: false,
            base_from_policy,
            override_reason,
        })
    }

    /// Marks the spec materialized after worktree creation.
    pub fn mark_materialized(&mut self, base_sha: impl Into<String>, head_commit: &str) {
        self.base_sha = base_sha.into();
        self.materialized = true;
        let _ = head_commit;
    }

    /// Updates resolved base sha after fetch/sync.
    pub fn set_base_sha(&mut self, base_sha: impl Into<String>) {
        self.base_sha = base_sha.into();
    }

    /// Changes base branch metadata (lazy or preview path).
    pub fn set_base_branch(
        &mut self,
        branch: GitBranchName,
        from_policy: bool,
        override_reason: Option<String>,
    ) {
        self.base_branch = branch;
        self.base_from_policy = from_policy;
        self.override_reason = override_reason;
    }

    #[must_use]
    /// `card_id` accessor.
    pub fn card_id(&self) -> &CardId {
        &self.card_id
    }

    #[must_use]
    /// `base_remote` accessor.
    pub fn base_remote(&self) -> &str {
        &self.base_remote
    }

    #[must_use]
    /// `base_branch` accessor.
    pub fn base_branch(&self) -> &GitBranchName {
        &self.base_branch
    }

    #[must_use]
    /// `base_sha` accessor.
    pub fn base_sha(&self) -> &str {
        &self.base_sha
    }

    #[must_use]
    /// `branch_name` accessor.
    pub fn branch_name(&self) -> &GitBranchName {
        &self.branch_name
    }

    #[must_use]
    /// `worktree_path` accessor.
    pub fn worktree_path(&self) -> &str {
        &self.worktree_path
    }

    #[must_use]
    /// `materialized` accessor.
    pub const fn materialized(&self) -> bool {
        self.materialized
    }

    #[must_use]
    /// `base_from_policy` accessor.
    pub const fn base_from_policy(&self) -> bool {
        self.base_from_policy
    }

    #[must_use]
    /// `override_reason` accessor.
    pub fn override_reason(&self) -> Option<&str> {
        self.override_reason.as_deref()
    }

    /// Rehydrates a stored spec.
    #[allow(clippy::too_many_arguments)]
    /// `restore` accessor.
    pub fn restore(
        card_id: CardId,
        base_remote: impl Into<String>,
        base_branch: GitBranchName,
        base_sha: impl Into<String>,
        branch_name: GitBranchName,
        worktree_path: impl Into<String>,
        materialized: bool,
        base_from_policy: bool,
        override_reason: Option<String>,
    ) -> Result<Self, WorktreeError> {
        let worktree_path = worktree_path.into();
        if worktree_path.trim().is_empty() {
            return Err(WorktreeError::InvalidPath(worktree_path));
        }
        Ok(Self {
            card_id,
            base_remote: base_remote.into(),
            base_branch,
            base_sha: base_sha.into(),
            branch_name,
            worktree_path,
            materialized,
            base_from_policy,
            override_reason,
        })
    }
}
