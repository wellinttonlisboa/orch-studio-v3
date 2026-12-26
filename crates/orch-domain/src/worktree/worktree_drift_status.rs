//! [`WorktreeDriftStatus`] — layer-3 drift snapshot.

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
    /// Creates a drift snapshot.
    #[allow(clippy::too_many_arguments)]
    /// `new` accessor.
    pub fn new(
        behind_count: u32,
        ahead_count: u32,
        base_branch: impl Into<String>,
        base_sha: impl Into<String>,
        latest_base_sha: impl Into<String>,
        dirty_files: Vec<String>,
        has_conflicts: bool,
        offline_fallback: bool,
    ) -> Self {
        Self {
            behind_count,
            ahead_count,
            base_branch: base_branch.into(),
            base_sha: base_sha.into(),
            latest_base_sha: latest_base_sha.into(),
            dirty_files,
            has_conflicts,
            offline_fallback,
        }
    }

    #[must_use]
    /// `behind_count` accessor.
    pub const fn behind_count(&self) -> u32 {
        self.behind_count
    }

    #[must_use]
    /// `ahead_count` accessor.
    pub const fn ahead_count(&self) -> u32 {
        self.ahead_count
    }

    #[must_use]
    /// `base_branch` accessor.
    pub fn base_branch(&self) -> &str {
        &self.base_branch
    }

    #[must_use]
    /// `base_sha` accessor.
    pub fn base_sha(&self) -> &str {
        &self.base_sha
    }

    #[must_use]
    /// `latest_base_sha` accessor.
    pub fn latest_base_sha(&self) -> &str {
        &self.latest_base_sha
    }

    #[must_use]
    /// `dirty_files` accessor.
    pub fn dirty_files(&self) -> &[String] {
        &self.dirty_files
    }

    #[must_use]
    /// Returns `has_conflicts`.
    pub const fn has_conflicts(&self) -> bool {
        self.has_conflicts
    }

    #[must_use]
    /// `offline_fallback` accessor.
    pub const fn offline_fallback(&self) -> bool {
        self.offline_fallback
    }

    #[must_use]
    /// Returns `is_behind`.
    pub const fn is_behind(&self) -> bool {
        self.behind_count > 0
    }
}
