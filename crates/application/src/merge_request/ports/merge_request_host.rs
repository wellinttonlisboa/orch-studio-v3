//! [`MergeRequestHost`].

use domain::{
    HostPerson, MergeRequest, MergeRequestCode, MergeRequestSearch, MergeRequestSummary,
    NewMergeRequest,
};

use super::host_access::HostAccess;
use crate::shared::ports::PortError;

/// How many merge requests wait.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct MergeRequestCounts {
    /// All of them.
    pub open: u32,
    /// The ones of the person.
    pub mine: u32,
    /// The ones where a review was asked from the person.
    pub to_review: u32,
}

/// Part of a list of merge requests.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct MergeRequestPage {
    /// The ones changed last come first.
    pub merge_requests: Vec<MergeRequestSummary>,
    /// Where the next page begins. None on the last one.
    pub next: Option<String>,
    /// How many wait, whatever the list shows.
    pub counts: MergeRequestCounts,
}

/// Server with the merge requests of a project. The app only opens them there: who answers,
/// approves, and merges is the person, on the site.
#[async_trait::async_trait]
pub trait MergeRequestHost: Send + Sync {
    /// Whose sign-in it is.
    async fn person(&self, access: &HostAccess) -> Result<HostPerson, PortError>;

    /// Merge requests of the project.
    async fn search(
        &self,
        access: &HostAccess,
        search: &MergeRequestSearch,
    ) -> Result<MergeRequestPage, PortError>;

    /// The one that brings a branch: the one that waits or, without any, the last one.
    async fn of_branch(
        &self,
        access: &HostAccess,
        branch: &str,
    ) -> Result<Option<MergeRequestSummary>, PortError>;

    /// A whole merge request, but for its code.
    async fn read(&self, access: &HostAccess, number: u64) -> Result<MergeRequest, PortError>;

    /// What it changes, and what was said about it.
    async fn code(&self, access: &HostAccess, number: u64) -> Result<MergeRequestCode, PortError>;

    /// End of what a job of a pipeline wrote.
    async fn job_log(&self, access: &HostAccess, job: u64) -> Result<String, PortError>;

    /// Opens one and gives its number.
    async fn open(&self, access: &HostAccess, new: &NewMergeRequest) -> Result<u64, PortError>;
}
