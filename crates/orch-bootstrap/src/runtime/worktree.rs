//! Worktrees of cards.

use super::OrchRuntime;
use super::foundation::Foundation;
use orch_application::worktree::ports::{
    CardWorktreeGit, CardWorktreeGitSync, CardWorktreeSpecRepository, WorktreeMetadataRepository,
};
use orch_infrastructure::worktree::{
    CliCardWorktreeGit, CliCardWorktreeGitSync, SqliteCardWorktreeSpecRepository,
    SqliteWorktreeMetadataRepository,
};
use std::sync::Arc;

/// Worktrees of cards.
pub(super) struct WorktreePorts {
    pub(super) worktrees: Arc<dyn WorktreeMetadataRepository>,
    pub(super) worktree_specs: Arc<dyn CardWorktreeSpecRepository>,
    pub(super) worktree_git: Arc<dyn CardWorktreeGit>,
    pub(super) worktree_git_sync: Arc<dyn CardWorktreeGitSync>,
}

impl WorktreePorts {
    pub(super) fn wire(base: &Foundation) -> Self {
        let worktrees: Arc<dyn WorktreeMetadataRepository> =
            Arc::new(SqliteWorktreeMetadataRepository::new(base.database.clone()));
        let worktree_specs: Arc<dyn CardWorktreeSpecRepository> =
            Arc::new(SqliteCardWorktreeSpecRepository::new(base.database.clone()));
        let worktree_git: Arc<dyn CardWorktreeGit> = Arc::new(CliCardWorktreeGit);
        let worktree_git_sync: Arc<dyn CardWorktreeGitSync> = Arc::new(CliCardWorktreeGitSync);
        Self { worktrees, worktree_specs, worktree_git, worktree_git_sync }
    }
}

impl OrchRuntime {
    /// Card worktree metadata repository.
    #[must_use]
    pub fn worktrees(&self) -> &dyn WorktreeMetadataRepository {
        self.worktree.worktrees.as_ref()
    }

    /// Git worktree operations port.
    #[must_use]
    pub fn worktree_git(&self) -> &dyn CardWorktreeGit {
        self.worktree.worktree_git.as_ref()
    }

    /// Lazy/materialized worktree spec repository.
    #[must_use]
    pub fn worktree_specs(&self) -> &dyn CardWorktreeSpecRepository {
        self.worktree.worktree_specs.as_ref()
    }

    /// Git sync / drift / rebase helpers for card worktrees.
    #[must_use]
    pub fn worktree_git_sync(&self) -> &dyn CardWorktreeGitSync {
        self.worktree.worktree_git_sync.as_ref()
    }
}
