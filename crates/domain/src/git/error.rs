//! Git bounded-context errors.

use thiserror::Error;

/// Errors from git value objects.
#[derive(Debug, Error, Clone, PartialEq, Eq)]
pub enum GitError {
    /// Commit message was blank.
    #[error("git.empty_message")]
    EmptyCommitMessage,
    /// Branch ref failed validation.
    #[error("git.invalid_branch: {0}")]
    InvalidBranchName(String),
}
