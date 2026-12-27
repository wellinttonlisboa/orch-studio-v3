use application::merge_request::use_cases::{AgentRequest, FoundMergeRequest, MergeRequestDetails};
use domain::MergeRequestReviewer;
use serde::{Deserialize, Serialize};
use specta::Type;

use super::merge_request_summary_dto::MergeRequestSummaryDto;

/// Somebody who was asked to look at a merge request.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
pub struct ReviewerDto {
    /// Name.
    pub name: String,
    /// Handle.
    pub username: String,
    /// Whether the person agreed.
    pub approved: bool,
    /// Whether the person said something about it.
    pub reviewed: bool,
}

/// A whole merge request, but for its code.
#[derive(Debug, Clone, PartialEq, Serialize, Type)]
pub struct MergeRequestDto {
    /// What the list shows.
    pub summary: MergeRequestSummaryDto,
    /// Description, as it was written.
    pub description: String,
    /// When the last pipeline ended.
    pub pipeline_finished_at_unix_ms: Option<f64>,
    /// Names of the jobs that stopped it.
    pub failed_jobs: Vec<String>,
    /// Who was asked to look.
    pub reviewers: Vec<ReviewerDto>,
    /// Lines that it adds.
    pub added: u32,
    /// Lines that it removes.
    pub removed: u32,
}

/// Asks the agent of the card to solve something.
#[derive(Debug, Clone, Deserialize, Type)]
#[serde(tag = "about", rename_all = "snake_case")]
pub enum AskAgentAboutMergeRequestBody {
    /// Conversations of the review.
    Threads {
        /// Ids of them. Empty for all that wait.
        ids: Vec<String>,
    },
    /// The pipeline that failed.
    Pipeline,
}

impl From<AskAgentAboutMergeRequestBody> for AgentRequest {
    fn from(own: AskAgentAboutMergeRequestBody) -> Self {
        match own {
            AskAgentAboutMergeRequestBody::Threads { ids } => Self::Threads(ids),
            AskAgentAboutMergeRequestBody::Pipeline => Self::Pipeline,
        }
    }
}

impl From<MergeRequestReviewer> for ReviewerDto {
    fn from(own: MergeRequestReviewer) -> Self {
        Self {
            name: own.person.name,
            username: own.person.username,
            approved: own.approved,
            reviewed: own.reviewed,
        }
    }
}

impl From<MergeRequestDetails> for MergeRequestDto {
    #[allow(clippy::cast_precision_loss)]
    fn from(MergeRequestDetails { merge_request: own, page, card }: MergeRequestDetails) -> Self {
        let (finished, jobs) =
            own.pipeline.map(|own| (own.finished_at_unix_ms, own.failed_jobs)).unwrap_or_default();
        Self {
            summary: FoundMergeRequest { merge_request: own.summary, page, card }.into(),
            description: own.description,
            pipeline_finished_at_unix_ms: finished.map(|own| own as f64),
            failed_jobs: jobs.into_iter().map(|own| own.name).collect(),
            reviewers: own.reviewers.into_iter().map(Into::into).collect(),
            added: own.added,
            removed: own.removed,
        }
    }
}
