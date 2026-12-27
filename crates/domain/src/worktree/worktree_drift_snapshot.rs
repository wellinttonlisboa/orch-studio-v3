//! Snapshot values for [`super::WorktreeDriftStatus`].

use super::WorktreeDriftStatus;

/// Collected drift metrics for a card worktree.
pub struct WorktreeDriftSnapshot {
    /// Commits the card branch is behind its base.
    pub behind_count: u32,
    /// Commits the card branch is ahead of its base.
    pub ahead_count: u32,
    /// Configured integration branch name.
    pub base_branch: String,
    /// Base SHA when the spec was last resolved.
    pub base_sha: String,
    /// Current tip of the integration branch.
    pub latest_base_sha: String,
    /// Uncommitted paths in the worktree.
    pub dirty_files: Vec<String>,
    /// Whether a rebase or merge left conflicts.
    pub has_conflicts: bool,
    /// Whether local refs were used instead of a remote fetch.
    pub offline_fallback: bool,
}

impl WorktreeDriftSnapshot {
    /// Builds a drift status value object.
    #[must_use]
    pub fn into_status(self) -> WorktreeDriftStatus {
        WorktreeDriftStatus::from_snapshot(self)
    }
}
