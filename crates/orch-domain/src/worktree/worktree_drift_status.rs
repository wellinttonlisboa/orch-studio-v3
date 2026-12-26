//! [`WorktreeDriftStatus`] — layer-3 drift snapshot.

use super::worktree_drift_snapshot::WorktreeDriftSnapshot;

/// Drift between card branch and its configured integration base.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WorktreeDriftStatus {
    behind_count: u32,
    ahead_count: u32,
    base_branch: String,
    base_sha: String,
    latest_base_sha: String,
    dirty_files: Vec<String>,
    has_conflicts: bool,
    offline_fallback: bool,
}

impl WorktreeDriftStatus {
    pub(crate) fn from_snapshot(snapshot: WorktreeDriftSnapshot) -> Self {
        Self {
            behind_count: snapshot.behind_count,
            ahead_count: snapshot.ahead_count,
            base_branch: snapshot.base_branch,
            base_sha: snapshot.base_sha,
            latest_base_sha: snapshot.latest_base_sha,
            dirty_files: snapshot.dirty_files,
            has_conflicts: snapshot.has_conflicts,
            offline_fallback: snapshot.offline_fallback,
        }
    }

    /// Commits the card branch is behind the integration base.
    #[must_use]
    pub const fn behind_count(&self) -> u32 {
        self.behind_count
    }

    /// Commits the card branch is ahead of the integration base.
    #[must_use]
    pub const fn ahead_count(&self) -> u32 {
        self.ahead_count
    }

    /// Configured integration branch short name.
    #[must_use]
    pub fn base_branch(&self) -> &str {
        &self.base_branch
    }

    /// Base SHA recorded on the worktree spec.
    #[must_use]
    pub fn base_sha(&self) -> &str {
        &self.base_sha
    }

    /// Current tip SHA of the integration branch.
    #[must_use]
    pub fn latest_base_sha(&self) -> &str {
        &self.latest_base_sha
    }

    /// Uncommitted paths in the worktree.
    #[must_use]
    pub fn dirty_files(&self) -> &[String] {
        &self.dirty_files
    }

    /// Whether the worktree has unresolved merge/rebase conflicts.
    #[must_use]
    pub const fn has_conflicts(&self) -> bool {
        self.has_conflicts
    }

    /// Whether local refs were used when the remote could not be fetched.
    #[must_use]
    pub const fn offline_fallback(&self) -> bool {
        self.offline_fallback
    }

    /// Whether the card branch is behind the integration base.
    #[must_use]
    pub const fn is_behind(&self) -> bool {
        self.behind_count > 0
    }
}
