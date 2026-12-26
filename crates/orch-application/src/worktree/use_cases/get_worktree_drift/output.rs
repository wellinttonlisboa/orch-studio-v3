//! Query input for the use case.
use orch_domain::WorktreeDriftStatus;

/// Drift snapshot for a card worktree.
pub struct GetWorktreeDriftOutput {
    /// Drift.
    pub drift: WorktreeDriftStatus,
}
