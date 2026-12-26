//! List interactive approvals use case.

use crate::permissions::ports::InteractiveApprovalRepository;
use crate::shared::ports::PortError;
use orch_domain::{InteractiveApprovalRequest, InteractiveApprovalStatus, ProjectId};

/// Filters for listing interactive approvals.
pub struct ListInteractiveApprovalsQuery {
    /// Optional project scope.
    pub project_id: Option<ProjectId>,
    /// Optional status filter.
    pub status: Option<InteractiveApprovalStatus>,
}

/// Listed interactive approvals.
pub struct ListInteractiveApprovalsOutput {
    /// Matching rows.
    pub items: Vec<InteractiveApprovalRequest>,
}

/// Lists interactive permission approvals.
pub struct ListInteractiveApprovalsHandler<'a> {
    approvals: &'a dyn InteractiveApprovalRepository,
}

impl<'a> ListInteractiveApprovalsHandler<'a> {
    /// Creates the handler.
    pub const fn new(approvals: &'a dyn InteractiveApprovalRepository) -> Self {
        Self { approvals }
    }

    /// Returns approvals filtered by project and status.
    pub async fn handle(
        &self,
        query: ListInteractiveApprovalsQuery,
    ) -> Result<ListInteractiveApprovalsOutput, PortError> {
        let mut items = self.approvals.list(query.project_id.as_ref(), query.status).await?;
        items.sort_by(|left, right| {
            right
                .created_at_unix_ms()
                .cmp(&left.created_at_unix_ms())
                .then_with(|| left.id().as_str().cmp(right.id().as_str()))
        });
        Ok(ListInteractiveApprovalsOutput { items })
    }
}
