//! Worktrees of cards.

use super::Runtime;
use super::foundation::Foundation;
use application::worktree::ports::{
    CardWorktreeClone, CardWorktreeGit, CardWorktreeGitSync, CardWorktreeSpecRepository,
    WorktreeMetadataRepository, WorktreeRemovalAskRepository, WorktreeSettingsRepository,
};
use application::worktree::provision_card_worktree_deps::ProvisionCardWorktreeDeps;
use application::worktree::services::CardFolder;
use application::worktree::use_cases::answer_worktree_removal::AnswerWorktreeRemovalHandler;
use application::worktree::use_cases::ask_remove_card_worktree::AskRemoveCardWorktreeHandler;
use application::worktree::use_cases::detect_merged_card_worktrees::DetectMergedCardWorktreesHandler;
use application::worktree::use_cases::get_card_worktree_status::GetCardWorktreeStatusHandler;
use application::worktree::use_cases::get_worktree_settings::GetWorktreeSettingsHandler;
use application::worktree::use_cases::list_card_worktree_statuses::ListCardWorktreeStatusesHandler;
use application::worktree::use_cases::list_worktree_removal_asks::ListWorktreeRemovalAsksHandler;
use application::worktree::use_cases::materialize_card_worktree::MaterializeCardWorktreeHandler;
use application::worktree::use_cases::provision_card_worktree::ProvisionCardWorktreeHandler;
use application::worktree::use_cases::save_worktree_settings::SaveWorktreeSettingsHandler;
use infrastructure::worktree::{
    CliCardWorktreeGit, CliCardWorktreeGitSync, CloneHeavyDirs, FsWorktreeSettingsRepository,
    SqliteCardWorktreeSpecRepository, SqliteWorktreeMetadataRepository,
    SqliteWorktreeRemovalAskRepository,
};
use std::sync::Arc;

/// Worktrees of cards.
pub(super) struct WorktreePorts {
    pub(super) worktrees: Arc<dyn WorktreeMetadataRepository>,
    pub(super) worktree_specs: Arc<dyn CardWorktreeSpecRepository>,
    pub(super) worktree_git: Arc<dyn CardWorktreeGit>,
    pub(super) worktree_git_sync: Arc<dyn CardWorktreeGitSync>,
    pub(super) worktree_settings: Arc<dyn WorktreeSettingsRepository>,
    pub(super) worktree_clone: Arc<dyn CardWorktreeClone>,
    pub(super) worktree_asks: Arc<dyn WorktreeRemovalAskRepository>,
}

impl WorktreePorts {
    pub(super) fn wire(base: &Foundation) -> Self {
        let worktrees: Arc<dyn WorktreeMetadataRepository> =
            Arc::new(SqliteWorktreeMetadataRepository::new(base.database.clone()));
        let worktree_specs: Arc<dyn CardWorktreeSpecRepository> =
            Arc::new(SqliteCardWorktreeSpecRepository::new(base.database.clone()));
        let worktree_git: Arc<dyn CardWorktreeGit> = Arc::new(CliCardWorktreeGit);
        let worktree_git_sync: Arc<dyn CardWorktreeGitSync> = Arc::new(CliCardWorktreeGitSync);
        let worktree_settings: Arc<dyn WorktreeSettingsRepository> =
            Arc::new(FsWorktreeSettingsRepository);
        let worktree_clone: Arc<dyn CardWorktreeClone> = Arc::new(CloneHeavyDirs);
        let worktree_asks: Arc<dyn WorktreeRemovalAskRepository> =
            Arc::new(SqliteWorktreeRemovalAskRepository::new(base.database.clone()));
        Self {
            worktrees,
            worktree_specs,
            worktree_git,
            worktree_git_sync,
            worktree_settings,
            worktree_clone,
            worktree_asks,
        }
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

    /// Worktree settings of a project.
    #[must_use]
    pub fn worktree_settings(&self) -> &dyn WorktreeSettingsRepository {
        self.worktree.worktree_settings.as_ref()
    }

    /// Copy-on-write clone of heavy folders.
    #[must_use]
    pub fn worktree_clone(&self) -> &dyn CardWorktreeClone {
        self.worktree.worktree_clone.as_ref()
    }

    /// Pending asks to remove a card worktree.
    #[must_use]
    pub fn worktree_asks(&self) -> &dyn WorktreeRemovalAskRepository {
        self.worktree.worktree_asks.as_ref()
    }

    /// Spec and, when asked, the folder of a card.
    #[must_use]
    pub fn provision_card_worktree(&self) -> ProvisionCardWorktreeHandler<'_> {
        ProvisionCardWorktreeHandler::new(ProvisionCardWorktreeDeps {
            projects: self.projects(),
            boards: self.boards(),
            config: self.project_config_reader(),
            specs: self.worktree_specs(),
            git_inspector: self.git_workspace_inspector(),
            worktrees: self.worktrees(),
            git: self.worktree_git(),
            git_sync: self.worktree_git_sync(),
            settings: self.worktree_settings(),
            clone: self.worktree_clone(),
            activity: self.activity_sink(),
        })
    }

    /// Status of one card worktree.
    #[must_use]
    pub fn card_worktree_status(&self) -> GetCardWorktreeStatusHandler<'_> {
        GetCardWorktreeStatusHandler::new(
            self.projects(),
            self.boards(),
            self.worktree_specs(),
            self.worktree_git(),
        )
    }

    /// Status of every card worktree.
    #[must_use]
    pub fn card_worktree_statuses(&self) -> ListCardWorktreeStatusesHandler<'_> {
        ListCardWorktreeStatusesHandler::new(
            self.projects(),
            self.boards(),
            self.worktree_specs(),
            self.worktree_git(),
        )
    }

    /// Reads worktree settings.
    #[must_use]
    pub fn get_worktree_settings(&self) -> GetWorktreeSettingsHandler<'_> {
        GetWorktreeSettingsHandler::new(self.projects(), self.worktree_settings())
    }

    /// Writes worktree settings.
    #[must_use]
    pub fn save_worktree_settings(&self) -> SaveWorktreeSettingsHandler<'_> {
        SaveWorktreeSettingsHandler::new(self.projects(), self.worktree_settings())
    }

    /// Records a Keep or Remove ask.
    #[must_use]
    pub fn ask_remove_card_worktree(&self) -> AskRemoveCardWorktreeHandler<'_> {
        AskRemoveCardWorktreeHandler::new(
            self.projects(),
            self.boards(),
            self.worktree_specs(),
            self.worktree_git(),
            self.worktree_asks(),
            self.activity_sink(),
        )
    }

    /// Applies Keep or Remove.
    #[must_use]
    pub fn answer_worktree_removal(&self) -> AnswerWorktreeRemovalHandler<'_> {
        AnswerWorktreeRemovalHandler::new(
            self.projects(),
            self.worktrees(),
            self.worktree_git(),
            self.worktree_asks(),
            self.activity_sink(),
        )
    }

    /// Lists pending removal asks.
    #[must_use]
    pub fn list_worktree_removal_asks(&self) -> ListWorktreeRemovalAsksHandler<'_> {
        ListWorktreeRemovalAsksHandler::new(self.worktree_asks())
    }

    /// Asks when a branch is merged or a card is Done.
    #[must_use]
    pub fn detect_merged_card_worktrees(&self) -> DetectMergedCardWorktreesHandler<'_> {
        DetectMergedCardWorktreesHandler::new(
            self.projects(),
            self.boards(),
            self.worktree_specs(),
            self.worktree_git(),
            self.worktree_asks(),
            self.activity_sink(),
        )
    }
}
