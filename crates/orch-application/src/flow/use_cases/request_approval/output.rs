//! Handler output.

use orch_domain::ApprovalRequest;

/// Newly created approval request.
pub struct RequestApprovalOutput {
    /// Persisted pending approval.
    pub approval: ApprovalRequest,
}
