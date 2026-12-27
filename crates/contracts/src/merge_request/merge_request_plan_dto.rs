use application::merge_request::use_cases::MergeRequestPlan;
use serde::{Deserialize, Serialize};
use specta::Type;

/// What would go in the merge request of a card.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
pub struct MergeRequestPlanDto {
    /// Branch of the card.
    pub source_branch: String,
    /// Branch it goes to.
    pub target_branch: String,
    /// Commits that the other branch does not have. None when the branch does not exist yet.
    pub commits: Option<u32>,
    /// Of these, the ones that were never sent.
    pub commits_to_send: u32,
    /// Files with changes that are in no commit, and stay behind.
    pub uncommitted_files: u32,
}

/// Opens the merge request of a card.
#[derive(Debug, Clone, Deserialize, Type)]
pub struct OpenMergeRequestBody {
    /// Title.
    pub title: String,
    /// Description.
    pub description: String,
    /// Branch it goes to.
    pub target_branch: String,
    /// Whether it is not ready yet.
    pub draft: bool,
}

/// One that was just opened.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
pub struct OpenedMergeRequestDto {
    /// Its number.
    pub number: u32,
}

impl From<MergeRequestPlan> for MergeRequestPlanDto {
    fn from(own: MergeRequestPlan) -> Self {
        Self {
            source_branch: own.source.as_str().to_owned(),
            target_branch: own.target.as_str().to_owned(),
            commits: own.outgoing.map(|own| own.commits),
            commits_to_send: own.outgoing.map_or(0, |own| own.to_send),
            uncommitted_files: u32::try_from(own.uncommitted_files).unwrap_or(u32::MAX),
        }
    }
}
