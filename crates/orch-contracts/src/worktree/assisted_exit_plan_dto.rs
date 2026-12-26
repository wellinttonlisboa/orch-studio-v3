#![allow(missing_docs)]
use orch_domain::{AssistedExitPlan, BlockedReason};
use serde::{Deserialize, Serialize};
use specta::Type;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum BlockedReasonDto {
    DirtyWorkingTree { files: Vec<String> },
    DriftBehind { behind_count: u32 },
    HasConflicts,
    NotPushed,
    VerificationFailed { detail: String },
    Other { message: String },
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
pub struct AssistedExitPlanDto {
    /// Wire field `ready`.
    pub ready: bool,
    /// Wire field `target_base_branch`.
    pub target_base_branch: String,
    /// Wire field `feature_branch`.
    pub feature_branch: String,
    /// Wire field `pr_url`.
    pub pr_url: Option<String>,
    /// Wire field `gh_command_preview`.
    pub gh_command_preview: Option<String>,
    /// Wire field `blockers`.
    pub blockers: Vec<BlockedReasonDto>,
    /// Wire field `clean_working_tree`.
    pub clean_working_tree: bool,
    /// Wire field `drift_behind`.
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
