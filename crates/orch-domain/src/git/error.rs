//! Git bounded-context errors.

use thiserror::Error;

/// Errors from git value objects.
#[derive(Debug, Error, Clone, PartialEq, Eq)]
pub enum GitError {
    /// Commit message was blank.
    #[error("commit message must not be empty")]
    EmptyCommitMessage,
    /// Branch ref failed validation.
    #[error("invalid branch name: {0}")]
    InvalidBranchName(String),
}
