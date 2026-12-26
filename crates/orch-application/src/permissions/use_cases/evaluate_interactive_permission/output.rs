//! [`EvaluateInteractivePermissionOutput`].

use orch_domain::{InteractiveApprovalRequest, PermissionEvaluation};

/// Result of permission evaluation.
pub struct EvaluateInteractivePermissionOutput {
    /// Evaluation outcome.
    pub evaluation: PermissionEvaluation,
    /// Persisted approval when evaluation requires human gate.
    pub saved_approval: Option<InteractiveApprovalRequest>,
}
