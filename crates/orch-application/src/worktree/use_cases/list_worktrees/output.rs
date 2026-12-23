//! Handler output.

use orch_domain::CardWorktree;

/// Worktrees registered for the project.
pub struct ListWorktreesOutput {
    /// Worktree rows including dirty flags.
    pub worktrees: Vec<CardWorktree>,
}
