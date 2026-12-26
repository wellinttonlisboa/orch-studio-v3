//! [`AssistedExitPlan`] — assisted PR exit readiness.

use super::assisted_exit_plan_snapshot::AssistedExitPlanSnapshot;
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
    pub(crate) fn from_snapshot(snapshot: AssistedExitPlanSnapshot) -> Self {
        Self {
            ready: snapshot.ready,
            target_base_branch: snapshot.target_base_branch,
            feature_branch: snapshot.feature_branch,
            pr_url: snapshot.pr_url,
            gh_command_preview: snapshot.gh_command_preview,
            blockers: snapshot.blockers,
            clean_working_tree: snapshot.clean_working_tree,
            drift_behind: snapshot.drift_behind,
        }
    }

    /// Whether assisted exit can open or prepare a pull request now.
    #[must_use]
    pub const fn ready(&self) -> bool {
        self.ready
    }

    /// Pull request target base branch.
    #[must_use]
    pub fn target_base_branch(&self) -> &str {
        &self.target_base_branch
    }

    /// Feature branch to merge.
    #[must_use]
    pub fn feature_branch(&self) -> &str {
        &self.feature_branch
    }

    /// Opened pull request URL when creation succeeded.
    #[must_use]
    pub fn pr_url(&self) -> Option<&str> {
        self.pr_url.as_deref()
    }

    /// Suggested non-interactive `gh` command when CLI auth is unavailable.
    #[must_use]
    pub fn gh_command_preview(&self) -> Option<&str> {
        self.gh_command_preview.as_deref()
    }

    /// Blocking reasons preventing exit.
    #[must_use]
    pub fn blockers(&self) -> &[BlockedReason] {
        &self.blockers
    }

    /// Whether the worktree working tree is clean.
    #[must_use]
    pub const fn clean_working_tree(&self) -> bool {
        self.clean_working_tree
    }

    /// Commits behind the integration base at planning time.
    #[must_use]
    pub const fn drift_behind(&self) -> u32 {
        self.drift_behind
    }
}
