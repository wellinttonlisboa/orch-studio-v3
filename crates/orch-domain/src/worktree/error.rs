//! Worktree bounded-context errors.

use thiserror::Error;

/// Errors for card git worktree invariants.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum WorktreeError {
    /// Branch name is empty or invalid.
    #[error("worktree.invalid_branch")]
    InvalidBranch(String),
    /// Worktree path is empty or invalid.
    #[error("worktree.invalid_path")]
    InvalidPath(String),
    /// A worktree already exists for the card.
    #[error("worktree.already_exists")]
    AlreadyExists,
    /// No worktree metadata exists for the card.
    #[error("worktree.not_found")]
    NotFound,
    /// Refused removal while the worktree has uncommitted changes.
    #[error("worktree.dirty_refused_removal")]
    DirtyRefusedRemoval,
    /// Path escapes the project root.
    #[error("worktree.path_traversal")]
    PathTraversal,
}
