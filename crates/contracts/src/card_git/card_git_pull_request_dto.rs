//! Card git pull request transport contract.

use domain::CardGitPullRequest;
use serde::{Deserialize, Serialize};
use specta::Type;

/// Pull request of a card branch.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct CardGitPullRequestDto {
    /// Number on the host.
    pub number: u64,
    /// Title.
    pub title: String,
    /// Description.
    pub body: String,
    /// Page on the host.
    pub url: String,
    /// Whether it is a draft.
    pub draft: bool,
    /// Checks chip: `passing`, `failing`, `pending`, or `none`.
    pub checks: String,
    /// Base branch.
    pub base: String,
}

impl From<&CardGitPullRequest> for CardGitPullRequestDto {
    fn from(value: &CardGitPullRequest) -> Self {
        Self {
            number: value.number(),
            title: value.title().to_owned(),
            body: value.body().to_owned(),
            url: value.url().to_owned(),
            draft: value.draft(),
            checks: value.checks().to_owned(),
            base: value.base().to_owned(),
        }
    }
}
