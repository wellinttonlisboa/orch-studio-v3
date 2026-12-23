//! Handler output.

use orch_domain::ApprovalRequest;
/// Result payload.
pub struct ListApprovalsOutput {
    /// `approvals` field.
    pub approvals: Vec<ApprovalRequest>,
}
