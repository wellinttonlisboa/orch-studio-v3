//! [`GetCardGitStatusHandler`].

use domain::{CardGitPullRequest, CardGitStatus, CardGitStatusParts, PipelineState};

use crate::activity::ports::ActivitySink;
use crate::card_git::ports::CardGitRepository;
use crate::card_git::resolve_card_git_folder::CardGitFolders;
use crate::merge_request::use_cases::{CardMergeRequestQuery, GetCardMergeRequestHandler};
use crate::shared::ports::PortError;

/// Status of one card worktree.
pub struct GetCardGitStatusQuery {
    /// Project.
    pub project_id: String,
    /// Card.
    pub card_id: String,
}

/// Status payload.
pub struct GetCardGitStatusOutput {
    /// Snapshot.
    pub status: CardGitStatus,
}

/// Reads staged, unstaged, and untracked files, ahead/behind, commits, and the pull request.
pub struct GetCardGitStatusHandler<'a> {
    folders: CardGitFolders<'a>,
    git: &'a dyn CardGitRepository,
    merge_request: Option<GetCardMergeRequestHandler<'a>>,
    activity: &'a dyn ActivitySink,
}

impl<'a> GetCardGitStatusHandler<'a> {
    /// Creates the handler.
    #[must_use]
    pub const fn new(
        folders: CardGitFolders<'a>,
        git: &'a dyn CardGitRepository,
        merge_request: Option<GetCardMergeRequestHandler<'a>>,
        activity: &'a dyn ActivitySink,
    ) -> Self {
        Self { folders, git, merge_request, activity }
    }

    /// Runs the use case.
    pub async fn handle(
        &self,
        query: GetCardGitStatusQuery,
    ) -> Result<GetCardGitStatusOutput, PortError> {
        let folder = self.folders.open(&query.project_id, &query.card_id).await?;
        let snapshot =
            self.git.snapshot(&folder.worktree, folder.spec.base_branch().as_str()).await?;
        let pull_request = self.pull_request(&query).await;
        let _ = self.activity;
        Ok(GetCardGitStatusOutput {
            status: CardGitStatus::new(CardGitStatusParts {
                card_id: folder.card_id.as_str().to_owned(),
                human_id: folder.human_id,
                branch: folder.spec.branch_name().as_str().to_owned(),
                base: folder.spec.base_branch().as_str().to_owned(),
                path: folder.spec.worktree_path().to_owned(),
                ahead: snapshot.ahead,
                behind: snapshot.behind,
                additions: snapshot.additions,
                deletions: snapshot.deletions,
                files: snapshot.files,
                commits: snapshot.commits,
                pull_request,
            }),
        })
    }

    async fn pull_request(&self, query: &GetCardGitStatusQuery) -> Option<CardGitPullRequest> {
        let handler = self.merge_request.as_ref()?;
        let found = handler
            .handle(CardMergeRequestQuery {
                project_id: query.project_id.clone(),
                card_id: query.card_id.clone(),
            })
            .await
            .ok()
            .flatten()?;
        let checks = match found.merge_request.pipeline {
            Some(PipelineState::Passed) => "passing",
            Some(PipelineState::Failed) => "failing",
            Some(PipelineState::Running | PipelineState::Stopped) => "pending",
            None => "none",
        };
        Some(CardGitPullRequest::new(
            found.merge_request.number,
            found.merge_request.title,
            String::new(),
            found.page,
            found.merge_request.draft,
            checks,
            found.merge_request.target_branch,
        ))
    }
}
