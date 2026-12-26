//! [`RequestApprovalHandler`].

use orch_domain::{ApprovalId, ApprovalRequest, ApprovalScope, CardId, ProjectId};

use super::output::RequestApprovalOutput;
use super::query::RequestApprovalQuery;
use crate::board::ports::BoardRepository;
use crate::flow::ports::ApprovalRepository;
use crate::project::ports::ProjectRepository;
use crate::shared::ports::{Clock, PortError, domain_unix_ms};
use crate::shared::unique_entity_id::unique_entity_id;

/// Creates a pending approval request for a card scope.
pub struct RequestApprovalHandler<'a> {
    projects: &'a dyn ProjectRepository,
    boards: &'a dyn BoardRepository,
    approvals: &'a dyn ApprovalRepository,
    clock: &'a dyn Clock,
}

impl<'a> RequestApprovalHandler<'a> {
    /// Creates the handler.
    #[must_use]
    pub const fn new(
        projects: &'a dyn ProjectRepository,
        boards: &'a dyn BoardRepository,
        approvals: &'a dyn ApprovalRepository,
        clock: &'a dyn Clock,
    ) -> Self {
        Self { projects, boards, approvals, clock }
    }

    /// Persists a new pending approval.
    pub async fn handle(
        &self,
        query: RequestApprovalQuery,
    ) -> Result<RequestApprovalOutput, PortError> {
        let project_id =
            ProjectId::new(query.project_id).map_err(|e| PortError::Validation(e.to_string()))?;
        if self.projects.find_by_id(&project_id).await?.is_none() {
            return Err(PortError::Validation("project not found".into()));
        }
        let card_id =
            CardId::new(query.card_id).map_err(|e| PortError::Validation(e.to_string()))?;
        let board = self.boards.load(&project_id).await?;
        if board.card(&card_id).is_none() {
            return Err(PortError::Validation("card not found".into()));
        }
        let scope = ApprovalScope::new(query.scope_token, query.scope_label)
            .map_err(|e| PortError::Validation(e.to_string()))?;
        let now = domain_unix_ms(self.clock)?;
        let id = ApprovalId::new(unique_entity_id("approval", now))
            .map_err(|e| PortError::Validation(e.to_string()))?;
        let approval = ApprovalRequest::new_pending(
            id,
            card_id,
            scope,
            query.required,
            query.requested_by,
            now,
        );
        self.approvals.save(&project_id, &approval).await?;
        Ok(RequestApprovalOutput { approval })
    }
}
