//! [`ListInteractiveApprovalsQuery`].

use orch_domain::{InteractiveApprovalStatus, ProjectId};

/// Filters for listing interactive approvals.
pub struct ListInteractiveApprovalsQuery {
    /// Optional project scope.
    pub project_id: Option<ProjectId>,
    /// Optional status filter.
    pub status: Option<InteractiveApprovalStatus>,
}
