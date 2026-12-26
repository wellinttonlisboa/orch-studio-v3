//! DecideApprovalHandler use case.

use crate::flow::ports::ApprovalRepository;
use crate::shared::ports::{Clock, PortError, domain_unix_ms};
use orch_domain::{ApprovalId, ApprovalRequest, ProjectId};

/// Input for the use case.
pub struct DecideApprovalQuery {
    /// `project_id` field.
    pub project_id: String,
    /// `approval_id` field.
    pub approval_id: String,
    /// `decision` field.
    pub decision: String,
    /// `decided_by` field.
    pub decided_by: String,
    /// `rationale` field.
    pub rationale: Option<String>,
}

/// Updated approval request.
pub struct DecideApprovalOutput {
    /// Approval after the decision was applied.
    pub approval: ApprovalRequest,
}

/// Applies approve, deny, or revoke on a pending approval.
pub struct DecideApprovalHandler<'a> {
    approvals: &'a dyn ApprovalRepository,
    clock: &'a dyn Clock,
}

impl<'a> DecideApprovalHandler<'a> {
    /// Creates the handler.
    #[must_use]
    pub const fn new(approvals: &'a dyn ApprovalRepository, clock: &'a dyn Clock) -> Self {
        Self { approvals, clock }
    }

    /// Updates approval state from the decision token.
    pub async fn handle(
        &self,
        query: DecideApprovalQuery,
    ) -> Result<DecideApprovalOutput, PortError> {
        let project_id =
            ProjectId::new(query.project_id).map_err(|e| PortError::Validation(e.to_string()))?;
        let approval_id =
            ApprovalId::new(query.approval_id).map_err(|e| PortError::Validation(e.to_string()))?;
        let mut approval = self
            .approvals
            .find_by_id(&project_id, &approval_id)
            .await?
            .ok_or_else(|| PortError::Validation("approval not found".into()))?;
        let now = domain_unix_ms(self.clock)?;
        match query.decision.as_str() {
            "approve" => approval
                .approve(query.decided_by, query.rationale, now)
                .map_err(|e| PortError::Validation(e.to_string()))?,
            "deny" => approval
                .deny(query.decided_by, query.rationale, now)
                .map_err(|e| PortError::Validation(e.to_string()))?,
            "revoke" => approval
                .revoke(query.decided_by, query.rationale, now)
                .map_err(|e| PortError::Validation(e.to_string()))?,
            other => {
                return Err(PortError::Validation(format!("invalid approval decision: {other}")));
            }
        }
        self.approvals.save(&project_id, &approval).await?;
        Ok(DecideApprovalOutput { approval })
    }
}
