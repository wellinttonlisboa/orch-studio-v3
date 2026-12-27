//! [`MergeRequest`].

use super::merge_request_summary::{HostPerson, MergeRequestSummary};
use super::pipeline::Pipeline;

/// Somebody who was asked to look.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MergeRequestReviewer {
    /// Who.
    pub person: HostPerson,
    /// Whether the person agreed.
    pub approved: bool,
    /// Whether the person said something about it.
    pub reviewed: bool,
}

/// A whole merge request, but for its code.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MergeRequest {
    /// What the list shows.
    pub summary: MergeRequestSummary,
    /// Description, as it was written.
    pub description: String,
    /// The last pipeline.
    pub pipeline: Option<Pipeline>,
    /// Who was asked to look.
    pub reviewers: Vec<MergeRequestReviewer>,
    /// Lines that it adds.
    pub added: u32,
    /// Lines that it removes.
    pub removed: u32,
}
