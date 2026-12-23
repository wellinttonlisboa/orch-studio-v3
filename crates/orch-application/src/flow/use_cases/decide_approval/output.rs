//! Handler output.

use orch_domain::ApprovalRequest;

/// Updated approval request.
pub struct DecideApprovalOutput {
    /// Approval after the decision was applied.
    pub approval: ApprovalRequest,
}
