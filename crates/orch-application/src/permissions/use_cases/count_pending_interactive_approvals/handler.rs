//! [`CountPendingInteractiveApprovalsHandler`].

use super::output::CountPendingInteractiveApprovalsOutput;
use super::query::CountPendingInteractiveApprovalsQuery;
use crate::permissions::ports::InteractiveApprovalRepository;
use crate::shared::ports::PortError;

/// Counts pending interactive permission gates.
pub struct CountPendingInteractiveApprovalsHandler<'a> {
    approvals: &'a dyn InteractiveApprovalRepository,
}

impl<'a> CountPendingInteractiveApprovalsHandler<'a> {
    /// Creates the handler.
    pub const fn new(approvals: &'a dyn InteractiveApprovalRepository) -> Self {
        Self { approvals }
    }

    /// Returns the pending count for an optional project scope.
    pub async fn handle(
        &self,
        query: CountPendingInteractiveApprovalsQuery,
    ) -> Result<CountPendingInteractiveApprovalsOutput, PortError> {
        let count = self.approvals.count_pending(query.project_id.as_ref()).await?;
        Ok(CountPendingInteractiveApprovalsOutput { count })
    }
}
