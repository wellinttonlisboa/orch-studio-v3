//! [`DecideInteractiveApprovalHandler`].

use orch_domain::InteractiveApprovalId;

use super::output::DecideInteractiveApprovalOutput;
use super::query::DecideInteractiveApprovalQuery;
use crate::permissions::ports::{InteractiveApprovalRepository, SessionPermissionGrantStore};
use crate::shared::ports::{Clock, PortError, domain_unix_ms};

/// Applies approve-once, approve-for-session, or deny on a pending gate.
pub struct DecideInteractiveApprovalHandler<'a> {
    approvals: &'a dyn InteractiveApprovalRepository,
    session_grants: &'a dyn SessionPermissionGrantStore,
    clock: &'a dyn Clock,
}

impl<'a> DecideInteractiveApprovalHandler<'a> {
    /// Creates the handler.
    pub const fn new(
        approvals: &'a dyn InteractiveApprovalRepository,
        session_grants: &'a dyn SessionPermissionGrantStore,
        clock: &'a dyn Clock,
    ) -> Self {
        Self { approvals, session_grants, clock }
    }

    /// Persists the decision and records session grants when requested.
    pub async fn handle(
        &self,
        query: DecideInteractiveApprovalQuery,
    ) -> Result<DecideInteractiveApprovalOutput, PortError> {
        let approval_id = InteractiveApprovalId::new(query.approval_id)
            .map_err(|e| PortError::Validation(e.to_string()))?;
        let mut approval = self
            .approvals
            .find_by_id(&approval_id)
            .await?
            .ok_or_else(|| PortError::NotFound("interactive approval not found".into()))?;

        let now = domain_unix_ms(self.clock)?;
        approval
            .decide(query.decision, query.decided_by, query.rationale, now)
            .map_err(|e| PortError::Validation(e.to_string()))?;

        self.approvals.save(&approval).await?;

        if approval.session_grant_active() {
            self.session_grants
                .grant(approval.project_id(), approval.agent_profile_slug(), approval.action_kind())
                .await?;
        }

        Ok(DecideInteractiveApprovalOutput { approval })
    }
}
