//! [`ListMergeRequestsHandler`].

use domain::{Card, MergeRequestSearch, MergeRequestSummary, ProjectId};

use crate::board::ports::BoardRepository;
use crate::merge_request::cards_by_branch::CardsByBranch;
use crate::merge_request::ports::{MergeRequestCounts, MergeRequestHost};
use crate::merge_request::services::ProjectHost;
use crate::shared::ports::PortError;
use crate::worktree::ports::CardWorktreeSpecRepository;

/// Lists the merge requests of a project.
#[derive(Debug, Clone)]
pub struct ListMergeRequestsQuery {
    /// Project of the app.
    pub project_id: String,
    /// Which ones.
    pub search: MergeRequestSearch,
}

/// A merge request and the card whose branch it brings.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FoundMergeRequest {
    /// The merge request.
    pub merge_request: MergeRequestSummary,
    /// Its page on the site.
    pub page: String,
    /// Its card, while it is on the board.
    pub card: Option<Card>,
}

/// Part of a list.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ListMergeRequestsOutput {
    /// The ones changed last come first.
    pub merge_requests: Vec<FoundMergeRequest>,
    /// Where the next page begins.
    pub next: Option<String>,
    /// How many wait.
    pub counts: MergeRequestCounts,
}

/// Lists the merge requests of a project, each with its card.
pub struct ListMergeRequestsHandler<'a> {
    host: ProjectHost<'a>,
    merge_requests: &'a dyn MergeRequestHost,
    boards: &'a dyn BoardRepository,
    specs: &'a dyn CardWorktreeSpecRepository,
}

impl<'a> ListMergeRequestsHandler<'a> {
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
        query: ListMergeRequestsQuery,
    ) -> Result<ListMergeRequestsOutput, PortError> {
        let project_id = ProjectId::new(query.project_id).map_err(PortError::rejected)?;
        let (access, _) = self.host.access(&project_id).await?;
        let page = self.merge_requests.search(&access, &query.search).await?;
        let cards = CardsByBranch::read(self.boards, self.specs, &project_id).await?;
        let found = page.merge_requests.into_iter().map(|own| FoundMergeRequest {
            page: access.project.merge_request_page(own.number),
            card: cards.of(&own),
            merge_request: own,
        });
        Ok(ListMergeRequestsOutput {
            merge_requests: found.collect(),
            next: page.next,
            counts: page.counts,
        })
    }
}
