//! [`DecideInteractiveApprovalQuery`].

use orch_domain::InteractiveApprovalDecision;

/// Human decision on a pending interactive approval.
pub struct DecideInteractiveApprovalQuery {
    /// Approval id.
    pub approval_id: String,
    /// Decision token.
    pub decision: InteractiveApprovalDecision,
    /// Actor label.
    pub decided_by: String,
    /// Optional rationale.
    pub rationale: Option<String>,
}
