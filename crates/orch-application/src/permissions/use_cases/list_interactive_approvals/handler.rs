//! [`ListInteractiveApprovalsHandler`].

use super::output::ListInteractiveApprovalsOutput;
use super::query::ListInteractiveApprovalsQuery;
use crate::permissions::ports::InteractiveApprovalRepository;
use crate::shared::ports::PortError;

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
