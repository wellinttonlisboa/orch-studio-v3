//! Worktree bounded-context errors.

use thiserror::Error;

/// Errors for card git worktree invariants.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum WorktreeError {
    /// Branch name is empty or invalid.
    #[error("git.invalid_branch: {0}")]
    InvalidBranch(String),
    /// Worktree path is empty or invalid.
    #[error("file.unsafe_path: {0}")]
    InvalidPath(String),
    /// A worktree already exists for the card.
    #[error("worktree.already_exists")]
    AlreadyExists,
    /// No worktree metadata exists for the card.
    #[error("worktree.not_found")]
    NotFound,
    /// Refused removal while the worktree has uncommitted changes.
    #[error("worktree.has_changes")]
    DirtyRefusedRemoval,
    /// Path escapes the project root.
    #[error("file.unsafe_path")]
    PathTraversal,
}
