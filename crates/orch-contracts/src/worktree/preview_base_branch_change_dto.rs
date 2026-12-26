use orch_domain::PreviewBaseBranchChange;
use serde::{Deserialize, Serialize};
use specta::Type;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
/// Preview of changing a card integration base branch.
pub struct PreviewBaseBranchChangeDto {
    /// old_base_branch field on the wire.
    pub old_base_branch: String,
    /// new_base_branch field on the wire.
    pub new_base_branch: String,
    /// commits_to_replay field on the wire.
    pub commits_to_replay: Vec<String>,
    /// potential_conflict_warning field on the wire.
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
