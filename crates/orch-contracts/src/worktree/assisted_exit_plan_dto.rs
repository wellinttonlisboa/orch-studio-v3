//! Assisted exit plan and blocker DTOs.

use orch_domain::{AssistedExitPlan, BlockedReason};
use serde::{Deserialize, Serialize};
use specta::Type;

/// Reason assisted exit cannot proceed.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum BlockedReasonDto {
    /// Uncommitted paths in the worktree.
    DirtyWorkingTree {
        /// Dirty file paths relative to the worktree.
        files: Vec<String>,
    },
    /// Card branch is behind the integration base.
    DriftBehind {
        /// Number of commits behind.
        behind_count: u32,
    },
    /// Unresolved merge or rebase conflicts.
    HasConflicts,
    /// Feature branch has not been pushed to the remote.
    NotPushed,
    /// Automated verification failed before exit.
    VerificationFailed {
        /// Failure detail for the UI.
        detail: String,
    },
    /// Catch-all blocker with a message.
    Other {
        /// Human-readable blocker message.
        message: String,
    },
}

impl From<BlockedReason> for BlockedReasonDto {
    fn from(value: BlockedReason) -> Self {
        match value {
            BlockedReason::DirtyWorkingTree { files } => Self::DirtyWorkingTree { files },
            BlockedReason::DriftBehind { behind_count } => Self::DriftBehind { behind_count },
            BlockedReason::HasConflicts => Self::HasConflicts,
            BlockedReason::NotPushed => Self::NotPushed,
            BlockedReason::VerificationFailed { detail } => Self::VerificationFailed { detail },
            BlockedReason::Other { message } => Self::Other { message },
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
/// Assisted exit readiness plan on the wire.
pub struct AssistedExitPlanDto {
    /// Whether a pull request can be opened now.
    pub ready: bool,
    /// Pull request target base branch.
    pub target_base_branch: String,
    /// Card feature branch name.
    pub feature_branch: String,
    /// Opened pull request URL when creation succeeded.
    pub pr_url: Option<String>,
    /// Suggested `gh` command when CLI auth is unavailable.
    pub gh_command_preview: Option<String>,
    /// Blocking reasons preventing exit.
    pub blockers: Vec<BlockedReasonDto>,
    /// Whether the working tree is clean.
    pub clean_working_tree: bool,
    /// Commits behind the integration base.
    pub drift_behind: u32,
}

impl From<AssistedExitPlan> for AssistedExitPlanDto {
    fn from(value: AssistedExitPlan) -> Self {
        Self {
            ready: value.ready(),
            target_base_branch: value.target_base_branch().to_owned(),
            feature_branch: value.feature_branch().to_owned(),
            pr_url: value.pr_url().map(str::to_owned),
            gh_command_preview: value.gh_command_preview().map(str::to_owned),
            blockers: value.blockers().iter().cloned().map(BlockedReasonDto::from).collect(),
            clean_working_tree: value.clean_working_tree(),
            drift_behind: value.drift_behind(),
        }
    }
}
