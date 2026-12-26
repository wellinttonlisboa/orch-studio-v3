//! Permission evaluation result wire type.

use super::interactive_approval_dto::InteractiveApprovalDto;
use serde::{Deserialize, Serialize};
use specta::Type;

/// Allowed vs approval-required outcome.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct EvaluateInteractivePermissionResultDto {
    /// `allowed` or `approval_required`.
    pub outcome: String,
    /// Persisted approval when required.
    pub approval: Option<InteractiveApprovalDto>,
}

impl EvaluateInteractivePermissionResultDto {
    /// Allowed without approval.
    #[must_use]
    pub fn allowed() -> Self {
        Self { outcome: "allowed".to_owned(), approval: None }
    }

    /// Requires interactive approval.
    #[must_use]
    pub fn approval_required(approval: InteractiveApprovalDto) -> Self {
        Self { outcome: "approval_required".to_owned(), approval: Some(approval) }
    }
}
