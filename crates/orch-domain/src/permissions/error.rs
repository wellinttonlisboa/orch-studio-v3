//! Permissions bounded context errors.

use thiserror::Error;

/// Validation failures in the permissions model.
#[derive(Debug, Error, Clone, PartialEq, Eq)]
pub enum PermissionsError {
    /// Invalid permission mode token.
    #[error("request.invalid_value: {0}")]
    InvalidPermissionMode(String),
    /// Invalid requested action token.
    #[error("request.invalid_value: {0}")]
    InvalidRequestedAction(String),
    /// Invalid approval status token.
    #[error("request.invalid_value: {0}")]
    InvalidApprovalStatus(String),
    /// Invalid approval decision token.
    #[error("request.invalid_value: {0}")]
    InvalidApprovalDecision(String),
    /// Approval id failed validation.
    #[error("request.invalid_id: {0}")]
    InvalidApprovalRequestId(String),
    /// Approval is not pending.
    #[error("flow.approval_already_decided")]
    NotPending,
    /// Approval already expired.
    #[error("flow.approval_expired")]
    Expired,
}
