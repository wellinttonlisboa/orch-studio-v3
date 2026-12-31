//! Git actions of a card worktree.

use super::Runtime;
use application::card_git::ports::CardGitRepository;
use application::card_git::resolve_card_git_folder::CardGitFolders;
use application::card_git::use_cases::amend_card_git::AmendCardGitHandler;
use application::card_git::use_cases::commit_and_push_card_git::CommitAndPushCardGitHandler;
use application::card_git::use_cases::commit_card_git::CommitCardGitHandler;
use application::card_git::use_cases::discard_card_git_files::DiscardCardGitFilesHandler;
use application::card_git::use_cases::fetch_card_git::FetchCardGitHandler;
use application::card_git::use_cases::generate_card_git_message::GenerateCardGitMessageHandler;
use application::card_git::use_cases::get_card_git_diff::GetCardGitDiffHandler;
use application::card_git::use_cases::get_card_git_status::GetCardGitStatusHandler;
use application::card_git::use_cases::open_card_git_pr::OpenCardGitPrHandler;
use application::card_git::use_cases::pull_card_git::PullCardGitHandler;
use application::card_git::use_cases::push_card_git::PushCardGitHandler;
use application::card_git::use_cases::stage_card_git_files::StageCardGitFilesHandler;
use application::card_git::use_cases::sync_card_git::SyncCardGitHandler;
use application::card_git::use_cases::unstage_card_git_files::UnstageCardGitFilesHandler;
use application::merge_request::use_cases::{GetCardMergeRequestHandler, OpenMergeRequestHandler};
use infrastructure::git::CliCardGitRepository;
use std::sync::Arc;

/// Git of card worktrees.
pub(super) struct CardGitPorts {
    pub(super) git: Arc<dyn CardGitRepository>,
}

impl CardGitPorts {
    pub(super) fn wire() -> Self {
        Self { git: Arc::new(CliCardGitRepository) }
    }
}

impl Runtime {
    /// Git operations of a card worktree.
    #[must_use]
    pub fn card_git(&self) -> &dyn CardGitRepository {
        self.card_git.git.as_ref()
    }

    /// Finds the worktree of a card for git actions.
    #[must_use]
    pub fn card_git_folders(&self) -> CardGitFolders<'_> {
        CardGitFolders {
            projects: self.projects(),
            boards: self.boards(),
            specs: self.worktree_specs(),
            git: self.worktree_git(),
            additional_roots: self.additional_roots(),
        }
    }

    /// Status of a card worktree.
    #[must_use]
    pub fn get_card_git_status(&self) -> GetCardGitStatusHandler<'_> {
        GetCardGitStatusHandler::new(
            self.card_git_folders(),
            self.card_git(),
            Some(GetCardMergeRequestHandler::new(
                self.project_host(),
                self.merge_request_host(),
                self.worktree_specs(),
            )),
            self.activity_sink(),
        )
    }

    /// Stage files of a card worktree.
    #[must_use]
    pub fn stage_card_git_files(&self) -> StageCardGitFilesHandler<'_> {
        StageCardGitFilesHandler::new(
            self.card_git_folders(),
            self.card_git(),
            self.activity_sink(),
        )
    }

    /// Unstage files of a card worktree.
    #[must_use]
    pub fn unstage_card_git_files(&self) -> UnstageCardGitFilesHandler<'_> {
        UnstageCardGitFilesHandler::new(
            self.card_git_folders(),
            self.card_git(),
            self.activity_sink(),
        )
    }

    /// Discard files of a card worktree.
    #[must_use]
    pub fn discard_card_git_files(&self) -> DiscardCardGitFilesHandler<'_> {
        DiscardCardGitFilesHandler::new(
            self.card_git_folders(),
            self.card_git(),
            self.activity_sink(),
        )
    }

    /// Commit in a card worktree.
    #[must_use]
    pub fn commit_card_git(&self) -> CommitCardGitHandler<'_> {
        CommitCardGitHandler::new(self.card_git_folders(), self.card_git(), self.activity_sink())
    }

    /// Amend the last commit of a card worktree.
    #[must_use]
    pub fn amend_card_git(&self) -> AmendCardGitHandler<'_> {
        AmendCardGitHandler::new(self.card_git_folders(), self.card_git(), self.activity_sink())
    }

    /// Push the branch of a card.
    #[must_use]
    pub fn push_card_git(&self) -> PushCardGitHandler<'_> {
        PushCardGitHandler::new(self.card_git_folders(), self.card_git(), self.activity_sink())
    }

    /// Commit and push.
    #[must_use]
    pub fn commit_and_push_card_git(&self) -> CommitAndPushCardGitHandler<'_> {
        CommitAndPushCardGitHandler::new(self.commit_card_git(), self.push_card_git())
    }

    /// Pull with rebase.
    #[must_use]
    pub fn pull_card_git(&self) -> PullCardGitHandler<'_> {
        PullCardGitHandler::new(self.card_git_folders(), self.card_git(), self.activity_sink())
    }

    /// Fetch remotes.
    #[must_use]
    pub fn fetch_card_git(&self) -> FetchCardGitHandler<'_> {
        FetchCardGitHandler::new(self.card_git_folders(), self.card_git(), self.activity_sink())
    }

    /// Sync with the base.
    #[must_use]
    pub fn sync_card_git(&self) -> SyncCardGitHandler<'_> {
        SyncCardGitHandler::new(self.card_git_folders(), self.card_git(), self.activity_sink())
    }

    /// Diff of a card worktree.
    #[must_use]
    pub fn get_card_git_diff(&self) -> GetCardGitDiffHandler<'_> {
        GetCardGitDiffHandler::new(self.card_git_folders(), self.card_git())
    }

    /// Suggested commit message.
    #[must_use]
    pub fn generate_card_git_message(&self) -> GenerateCardGitMessageHandler<'_> {
        GenerateCardGitMessageHandler::new(self.card_git_folders(), self.card_git())
    }

    /// Open the pull request of a card.
    #[must_use]
    pub fn open_card_git_pr(&self) -> OpenCardGitPrHandler<'_> {
        OpenCardGitPrHandler::new(
            self.card_git_folders(),
            OpenMergeRequestHandler::new(self.merge_request_host(), self.card_branches()),
            self.activity_sink(),
        )
    }
}
