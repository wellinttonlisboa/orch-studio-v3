use application::merge_request::use_cases::{FoundMergeRequest, ListMergeRequestsOutput};
use domain::Card;
use serde::Serialize;
use specta::Type;

/// The card whose branch a merge request brings.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
pub struct MergeRequestCardDto {
    /// Id of the card.
    pub id: String,
    /// Its title.
    pub title: String,
    /// Where it stands.
    pub stage: String,
}

/// A merge request in a list.
#[derive(Debug, Clone, PartialEq, Serialize, Type)]
pub struct MergeRequestSummaryDto {
    /// Number that people call it by.
    pub number: u32,
    /// Title.
    pub title: String,
    /// Whether it is not ready yet.
    pub draft: bool,
    /// `open`, `merged`, or `closed`.
    pub state: String,
    /// Branch it brings.
    pub source_branch: String,
    /// Branch it goes to.
    pub target_branch: String,
    /// Who opened it.
    pub author: Option<String>,
    /// `passed`, `failed`, `running`, or `stopped`. None without a pipeline.
    pub pipeline: Option<String>,
    /// How many people agreed.
    pub approvals_given: u32,
    /// How many still have to. None on a server that does not ask for them.
    pub approvals_left: Option<u32>,
    /// Conversations that wait for an end.
    pub open_threads: u32,
    /// Whether it fights with the other branch.
    pub conflicts: bool,
    /// When it changed last.
    pub updated_at_unix_ms: f64,
    /// Its page on the site.
    pub page: String,
    /// Its card, while it is on the board.
    pub card: Option<MergeRequestCardDto>,
}

/// Part of a list of merge requests.
#[derive(Debug, Clone, PartialEq, Serialize, Type)]
pub struct MergeRequestPageDto {
    /// The ones changed last come first.
    pub merge_requests: Vec<MergeRequestSummaryDto>,
    /// Where the next page begins. None on the last one.
    pub next: Option<String>,
    /// How many wait.
    pub open: u32,
    /// Of these, the ones of the person.
    pub mine: u32,
    /// Of these, the ones where a review was asked from the person.
    pub to_review: u32,
}

impl From<&Card> for MergeRequestCardDto {
    fn from(own: &Card) -> Self {
        Self {
            id: own.id().as_str().to_owned(),
            title: own.title().to_owned(),
            stage: own.stage().as_str().to_owned(),
        }
    }
}

impl From<FoundMergeRequest> for MergeRequestSummaryDto {
    #[allow(clippy::cast_precision_loss)]
    fn from(FoundMergeRequest { merge_request: own, page, card }: FoundMergeRequest) -> Self {
        Self {
            number: u32::try_from(own.number).unwrap_or(u32::MAX),
            title: own.title,
            draft: own.draft,
            state: own.state.as_str().to_owned(),
            source_branch: own.source_branch,
            target_branch: own.target_branch,
            author: own.author.map(|own| own.name),
            pipeline: own.pipeline.map(|own| own.as_str().to_owned()),
            approvals_given: own.approvals.given,
            approvals_left: own.approvals.left,
            open_threads: own.open_threads,
            conflicts: own.conflicts,
            updated_at_unix_ms: own.updated_at_unix_ms as f64,
            page,
            card: card.as_ref().map(Into::into),
        }
    }
}

impl From<ListMergeRequestsOutput> for MergeRequestPageDto {
    fn from(own: ListMergeRequestsOutput) -> Self {
        Self {
            merge_requests: own.merge_requests.into_iter().map(Into::into).collect(),
            next: own.next,
            open: own.counts.open,
            mine: own.counts.mine,
            to_review: own.counts.to_review,
        }
    }
}
