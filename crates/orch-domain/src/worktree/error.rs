//! Worktree bounded-context errors.

use thiserror::Error;

#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum WorktreeError {
    #[error("worktree.invalid_branch")]
    InvalidBranch(String),
    #[error("worktree.invalid_path")]
    InvalidPath(String),
    #[error("worktree.already_exists")]
    AlreadyExists,
    #[error("worktree.not_found")]
    NotFound,
    #[error("worktree.dirty_refused_removal")]
    DirtyRefusedRemoval,
    #[error("worktree.path_traversal")]
    PathTraversal,
}
