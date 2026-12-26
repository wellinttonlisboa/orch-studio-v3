//! [`DecideInteractiveApprovalOutput`].

use orch_domain::InteractiveApprovalRequest;

/// Updated approval after decision.
pub struct DecideInteractiveApprovalOutput {
    /// Persisted approval row.
    pub approval: InteractiveApprovalRequest,
}
