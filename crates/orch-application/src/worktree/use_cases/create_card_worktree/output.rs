//! Handler output.

use orch_domain::CardWorktree;

/// Created card worktree metadata.
pub struct CreateCardWorktreeOutput {
    /// Persisted worktree record.
    pub worktree: CardWorktree,
}
