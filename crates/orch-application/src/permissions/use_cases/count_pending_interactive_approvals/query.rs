//! [`CountPendingInteractiveApprovalsQuery`].

use orch_domain::ProjectId;

/// Counts pending interactive approvals.
pub struct CountPendingInteractiveApprovalsQuery {
    /// Optional project scope.
    pub project_id: Option<ProjectId>,
}
