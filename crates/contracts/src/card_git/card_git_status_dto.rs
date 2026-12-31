//! Card git status transport contract.

use domain::CardGitStatus;
use serde::{Deserialize, Serialize};
use specta::Type;

use super::card_git_commit_dto::CardGitCommitDto;
use super::card_git_file_dto::CardGitFileDto;
use super::card_git_pull_request_dto::CardGitPullRequestDto;

/// Git snapshot of a card worktree.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct CardGitStatusDto {
    /// Card id.
    pub card_id: String,
    /// Short human id.
    pub human_id: String,
    /// Card branch.
    pub branch: String,
    /// Base branch.
    pub base: String,
    /// Worktree path relative to the project.
    pub path: String,
    /// Commits ahead of the base.
    pub ahead: u32,
    /// Commits behind the base.
    pub behind: u32,
    /// Lines added against the base.
    pub additions: u32,
    /// Lines removed against the base.
    pub deletions: u32,
    /// Changed files.
    pub files: Vec<CardGitFileDto>,
    /// Commits on the branch.
    pub commits: Vec<CardGitCommitDto>,
    /// Open pull request.
    pub pull_request: Option<CardGitPullRequestDto>,
}

impl From<CardGitStatus> for CardGitStatusDto {
    fn from(value: CardGitStatus) -> Self {
        Self {
            card_id: value.card_id().to_owned(),
            human_id: value.human_id().to_owned(),
            branch: value.branch().to_owned(),
            base: value.base().to_owned(),
            path: value.path().to_owned(),
            ahead: value.ahead(),
            behind: value.behind(),
            additions: value.additions(),
            deletions: value.deletions(),
            files: value.files().iter().map(CardGitFileDto::from).collect(),
            commits: value.commits().iter().map(CardGitCommitDto::from).collect(),
            pull_request: value.pull_request().map(CardGitPullRequestDto::from),
        }
    }
}
