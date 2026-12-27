//! Worktrees of cards.

use super::Runtime;
use super::foundation::Foundation;
use application::worktree::ports::{
    CardWorktreeGit, CardWorktreeGitSync, CardWorktreeSpecRepository, WorktreeMetadataRepository,
};
use application::worktree::services::CardFolder;
use application::worktree::use_cases::materialize_card_worktree::MaterializeCardWorktreeHandler;
use infrastructure::worktree::{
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

impl Runtime {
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

    /// Finds where the work of each card is done.
    #[must_use]
    pub fn card_folders(&self) -> CardFolder<'_> {
        let making = MaterializeCardWorktreeHandler::new(
            self.projects(),
            self.worktree_specs(),
            self.worktrees(),
            self.worktree_git(),
            self.worktree_git_sync(),
        );
        CardFolder { specs: self.worktree_specs(), git: self.worktree_git(), making }
    }

    /// Git sync / drift / rebase helpers for card worktrees.
    #[must_use]
    pub fn worktree_git_sync(&self) -> &dyn CardWorktreeGitSync {
        self.worktree.worktree_git_sync.as_ref()
    }
}
