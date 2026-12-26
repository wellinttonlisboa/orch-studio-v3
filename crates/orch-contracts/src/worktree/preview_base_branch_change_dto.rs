#![allow(missing_docs)]
use orch_domain::PreviewBaseBranchChange;
use serde::{Deserialize, Serialize};
use specta::Type;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct PreviewBaseBranchChangeDto {
    /// Wire field `old_base_branch`.
    pub old_base_branch: String,
    /// Wire field `new_base_branch`.
    pub new_base_branch: String,
    /// Wire field `commits_to_replay`.
    pub commits_to_replay: Vec<String>,
    /// Wire field `potential_conflict_warning`.
    pub potential_conflict_warning: bool,
}

impl From<PreviewBaseBranchChange> for PreviewBaseBranchChangeDto {
    fn from(value: PreviewBaseBranchChange) -> Self {
        Self {
            old_base_branch: value.old_base_branch().to_owned(),
            new_base_branch: value.new_base_branch().to_owned(),
            commits_to_replay: value.commits_to_replay().to_vec(),
            potential_conflict_warning: value.potential_conflict_warning(),
        }
    }
}
