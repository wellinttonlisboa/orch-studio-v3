//! [`ReadMergeRequestHandler`].

use domain::{Card, MergeRequest, ProjectId};

use crate::board::ports::BoardRepository;
use crate::merge_request::cards_by_branch::CardsByBranch;
use crate::merge_request::ports::MergeRequestHost;
use crate::merge_request::services::ProjectHost;
use crate::shared::ports::PortError;
use crate::worktree::ports::CardWorktreeSpecRepository;

/// Opens a merge request.
#[derive(Debug, Clone)]
pub struct ReadMergeRequestQuery {
    /// Project of the app.
    pub project_id: String,
    /// Number of the merge request.
    pub number: u64,
}

/// A whole merge request and its card.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MergeRequestDetails {
    /// The merge request.
    pub merge_request: MergeRequest,
    /// Its page on the site.
    pub page: String,
    /// Its card, while it is on the board.
    pub card: Option<Card>,
}

/// Reads a merge request of a project.
pub struct ReadMergeRequestHandler<'a> {
    host: ProjectHost<'a>,
    merge_requests: &'a dyn MergeRequestHost,
    boards: &'a dyn BoardRepository,
    specs: &'a dyn CardWorktreeSpecRepository,
}

impl<'a> ReadMergeRequestHandler<'a> {
    /// Creates the handler.
    #[must_use]
    pub const fn new(
        host: ProjectHost<'a>,
        merge_requests: &'a dyn MergeRequestHost,
        boards: &'a dyn BoardRepository,
        specs: &'a dyn CardWorktreeSpecRepository,
    ) -> Self {
        Self { host, merge_requests, boards, specs }
    }

    /// Runs the use case.
    pub async fn handle(
        &self,
        query: ReadMergeRequestQuery,
    ) -> Result<MergeRequestDetails, PortError> {
        let project_id = ProjectId::new(query.project_id).map_err(PortError::rejected)?;
        let (access, _) = self.host.access(&project_id).await?;
        let merge_request = self.merge_requests.read(&access, query.number).await?;
        let cards = CardsByBranch::read(self.boards, self.specs, &project_id).await?;
        Ok(MergeRequestDetails {
            page: access.project.merge_request_page(query.number),
            card: cards.of(&merge_request.summary),
            merge_request,
        })
    }
}
