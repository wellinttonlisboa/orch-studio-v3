//! Merge request bounded-context errors.

use thiserror::Error;

/// What stops a project from having merge requests, or one from being opened.
#[derive(Debug, Error, Clone, PartialEq, Eq)]
pub enum MergeRequestError {
    /// The remote is a folder, or something that has no host.
    #[error("merge_request.unknown_remote")]
    UnknownRemote,
    /// The remote is of a service that is not GitLab.
    #[error("merge_request.not_gitlab: {0}")]
    NotGitLab(String),
    /// One without a title.
    #[error("merge_request.missing_title")]
    MissingTitle,
    /// The branch would go into itself.
    #[error("merge_request.same_branch: {0}")]
    SameBranch(String),
}
