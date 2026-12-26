//! [`AssistedExitPlan`] — assisted PR exit readiness.

use super::blocked_reason::BlockedReason;

/// Readiness plan for opening a pull request targeting the card base branch.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AssistedExitPlan {
    ready: bool,
    target_base_branch: String,
    feature_branch: String,
    pr_url: Option<String>,
    gh_command_preview: Option<String>,
    blockers: Vec<BlockedReason>,
    clean_working_tree: bool,
    drift_behind: u32,
}

impl AssistedExitPlan {
    /// Creates an assisted exit plan snapshot.
    #[allow(clippy::too_many_arguments)]
    /// `new` accessor.
    pub fn new(
        ready: bool,
        target_base_branch: impl Into<String>,
        feature_branch: impl Into<String>,
        pr_url: Option<String>,
        gh_command_preview: Option<String>,
        blockers: Vec<BlockedReason>,
        clean_working_tree: bool,
        drift_behind: u32,
    ) -> Self {
        Self {
            ready,
            target_base_branch: target_base_branch.into(),
            feature_branch: feature_branch.into(),
            pr_url,
            gh_command_preview,
            blockers,
            clean_working_tree,
            drift_behind,
        }
    }

    #[must_use]
    /// `ready` accessor.
    pub const fn ready(&self) -> bool {
        self.ready
    }

    #[must_use]
    /// `target_base_branch` accessor.
    pub fn target_base_branch(&self) -> &str {
        &self.target_base_branch
    }

    #[must_use]
    /// `feature_branch` accessor.
    pub fn feature_branch(&self) -> &str {
        &self.feature_branch
    }

    #[must_use]
    /// `pr_url` accessor.
    pub fn pr_url(&self) -> Option<&str> {
        self.pr_url.as_deref()
    }

    #[must_use]
    /// `gh_command_preview` accessor.
    pub fn gh_command_preview(&self) -> Option<&str> {
        self.gh_command_preview.as_deref()
    }

    #[must_use]
    /// `blockers` accessor.
    pub fn blockers(&self) -> &[BlockedReason] {
        &self.blockers
    }

    #[must_use]
    /// `clean_working_tree` accessor.
    pub const fn clean_working_tree(&self) -> bool {
        self.clean_working_tree
    }

    #[must_use]
    /// `drift_behind` accessor.
    pub const fn drift_behind(&self) -> u32 {
        self.drift_behind
    }
}
