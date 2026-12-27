//! Outcome of syncing a worktree with its base branch.

/// Result of rebase/merge onto latest base.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SyncWorktreeOutcome {
    /// Fast-forward or successful rebase/merge.
    Synced,
    /// Merge/rebase stopped with conflicts.
    Conflicts {
        /// Paths with conflicts.
        files: Vec<String>,
    },
    /// Operation could not start.
    Blocked {
        /// Human-readable reason.
        reason: String,
    },
}
