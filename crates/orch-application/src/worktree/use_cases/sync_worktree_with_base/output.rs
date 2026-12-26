//! Query input for the use case.
use orch_domain::SyncWorktreeOutcome;

/// Result of syncing a worktree with its base branch.
pub struct SyncWorktreeWithBaseOutput {
    /// Outcome.
    pub outcome: SyncWorktreeOutcome,
}
