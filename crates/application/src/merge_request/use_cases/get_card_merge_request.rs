//! [`GetCardMergeRequestHandler`].

use domain::{CardId, ProjectId};

use super::list_merge_requests::FoundMergeRequest;
use crate::merge_request::ports::MergeRequestHost;
use crate::merge_request::services::ProjectHost;
use crate::shared::ports::PortError;
use crate::worktree::ports::CardWorktreeSpecRepository;

/// Finds the merge request of a card.
#[derive(Debug, Clone)]
pub struct CardMergeRequestQuery {
    /// Project of the app.
    pub project_id: String,
    /// The card.
    pub card_id: String,
}

/// Finds the merge request that brings the branch of a card.
pub struct GetCardMergeRequestHandler<'a> {
    host: ProjectHost<'a>,
    merge_requests: &'a dyn MergeRequestHost,
    specs: &'a dyn CardWorktreeSpecRepository,
}

impl<'a> GetCardMergeRequestHandler<'a> {
    /// Creates the handler.
    #[must_use]
    pub const fn new(
        host: ProjectHost<'a>,
        merge_requests: &'a dyn MergeRequestHost,
        specs: &'a dyn CardWorktreeSpecRepository,
    ) -> Self {
        Self { host, merge_requests, specs }
    }

    /// Runs the use case. The card is not in the answer: who asks already has it.
    pub async fn handle(
        &self,
        query: CardMergeRequestQuery,
    ) -> Result<Option<FoundMergeRequest>, PortError> {
        let project_id = ProjectId::new(query.project_id).map_err(PortError::rejected)?;
        let card_id = CardId::new(query.card_id).map_err(PortError::rejected)?;
        let Some(spec) = self.specs.find_by_card(&project_id, &card_id).await? else {
            return Ok(None);
        };
        let (access, _) = self.host.access(&project_id).await?;
        let found = self.merge_requests.of_branch(&access, spec.branch_name().as_str()).await?;
        Ok(found.map(|merge_request| FoundMergeRequest {
            page: access.project.merge_request_page(merge_request.number),
            merge_request,
            card: None,
        }))
    }
}
