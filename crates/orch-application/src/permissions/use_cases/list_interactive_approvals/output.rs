//! [`ListInteractiveApprovalsOutput`].

use orch_domain::InteractiveApprovalRequest;

/// Listed interactive approvals.
pub struct ListInteractiveApprovalsOutput {
    /// Matching rows.
    pub items: Vec<InteractiveApprovalRequest>,
}
