//! [`ListApprovalsHandler`].

use orch_domain::{CardId, ProjectId};

use super::output::ListApprovalsOutput;
use super::query::ListApprovalsQuery;
use crate::flow::ports::ApprovalRepository;
use crate::shared::ports::PortError;

/// Lists approval requests for a project, optionally filtered by card.
pub struct ListApprovalsHandler<'a> {
    approvals: &'a dyn ApprovalRepository,
}

impl<'a> ListApprovalsHandler<'a> {
    /// Creates the handler.
    #[must_use]
    pub const fn new(approvals: &'a dyn ApprovalRepository) -> Self {
        Self { approvals }
    }

    /// Loads approvals from the repository.
    pub async fn handle(
        &self,
        query: ListApprovalsQuery,
    ) -> Result<ListApprovalsOutput, PortError> {
        let project_id =
            ProjectId::new(query.project_id).map_err(|e| PortError::Validation(e.to_string()))?;
        let mut approvals = self.approvals.list(&project_id).await?;
        if let Some(card_id) = query.card_id {
            let card_id = CardId::new(card_id).map_err(|e| PortError::Validation(e.to_string()))?;
            approvals.retain(|a| a.card_id() == &card_id);
        }
        Ok(ListApprovalsOutput { approvals })
    }
}
