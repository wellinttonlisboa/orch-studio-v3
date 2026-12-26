//! [`CardWorktreeSpec`] — layer-2 worktree intent and materialization state.

use super::restore_card_worktree_spec_input::RestoreCardWorktreeSpecInput;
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
    pub(crate) fn from_lazy_parts(
        card_id: CardId,
        base_remote: impl Into<String>,
        base_branch: GitBranchName,
        branch_name: GitBranchName,
        worktree_relative_path: impl Into<String>,
        base_from_policy: bool,
        override_reason: Option<String>,
    ) -> Self {
        Self {
            card_id,
            base_remote: base_remote.into(),
            base_branch,
            base_sha: String::new(),
            branch_name,
            worktree_path: worktree_relative_path.into(),
            materialized: false,
            base_from_policy,
            override_reason,
        }
    }

    /// Rehydrates a persisted worktree spec from storage.
    pub(crate) fn from_restore_input(input: RestoreCardWorktreeSpecInput) -> Self {
        Self {
            card_id: input.card_id,
            base_remote: input.base_remote,
            base_branch: input.base_branch,
            base_sha: input.base_sha,
            branch_name: input.branch_name,
            worktree_path: input.worktree_path,
            materialized: input.materialized,
            base_from_policy: input.base_from_policy,
            override_reason: input.override_reason,
        }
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

    /// Owning card identifier.
    #[must_use]
    pub fn card_id(&self) -> &CardId {
        &self.card_id
    }

    /// Default remote for the integration branch.
    #[must_use]
    pub fn base_remote(&self) -> &str {
        &self.base_remote
    }

    /// Integration branch used as the worktree base.
    #[must_use]
    pub fn base_branch(&self) -> &GitBranchName {
        &self.base_branch
    }

    /// Resolved SHA of the integration branch at materialization or sync.
    #[must_use]
    pub fn base_sha(&self) -> &str {
        &self.base_sha
    }

    /// Feature branch checked out in the worktree.
    #[must_use]
    pub fn branch_name(&self) -> &GitBranchName {
        &self.branch_name
    }

    /// Repo-relative worktree directory path.
    #[must_use]
    pub fn worktree_path(&self) -> &str {
        &self.worktree_path
    }

    /// Whether the worktree directory exists on disk.
    #[must_use]
    pub const fn materialized(&self) -> bool {
        self.materialized
    }

    /// Whether the base branch was inherited from project policy.
    #[must_use]
    pub const fn base_from_policy(&self) -> bool {
        self.base_from_policy
    }

    /// Optional human reason for a per-card base override.
    #[must_use]
    pub fn override_reason(&self) -> Option<&str> {
        self.override_reason.as_deref()
    }
}
