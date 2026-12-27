//! Snapshot values for [`super::AssistedExitPlan`].

use super::AssistedExitPlan;
use super::blocked_reason::BlockedReason;

/// Collected assisted-exit readiness fields.
pub struct AssistedExitPlanSnapshot {
    /// Whether the card can open a pull request now.
    pub ready: bool,
    /// Pull request base branch (never hardcoded `main`).
    pub target_base_branch: String,
    /// Card feature branch name.
    pub feature_branch: String,
    /// Opened pull request URL when GitHub CLI succeeded.
    pub pr_url: Option<String>,
    /// Suggested `gh` command when CLI auth is unavailable.
    pub gh_command_preview: Option<String>,
    /// Blocking reasons preventing exit.
    pub blockers: Vec<BlockedReason>,
    /// Working tree has no local changes.
    pub clean_working_tree: bool,
    /// Commits behind the integration branch.
    pub drift_behind: u32,
}

impl AssistedExitPlanSnapshot {
    /// Builds an assisted exit plan.
    #[must_use]
    pub fn into_plan(self) -> AssistedExitPlan {
        AssistedExitPlan::from_snapshot(self)
    }
}
