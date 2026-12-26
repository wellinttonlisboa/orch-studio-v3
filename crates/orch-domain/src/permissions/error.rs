//! Permissions bounded context errors.

use thiserror::Error;

/// Validation failures in the permissions model.
#[derive(Debug, Error, Clone, PartialEq, Eq)]
pub enum PermissionsError {
    /// Invalid permission mode token.
    #[error("invalid permission mode: {0}")]
    InvalidPermissionMode(String),
    /// Invalid requested action token.
    #[error("invalid requested action: {0}")]
    InvalidRequestedAction(String),
    /// Invalid approval status token.
    #[error("invalid approval status: {0}")]
    InvalidApprovalStatus(String),
    /// Invalid approval decision token.
    #[error("invalid approval decision: {0}")]
    InvalidApprovalDecision(String),
    /// Approval id failed validation.
    #[error("invalid approval request id: {0}")]
    InvalidApprovalRequestId(String),
    /// Approval is not pending.
    #[error("approval is not pending")]
    NotPending,
    /// Approval already expired.
    #[error("approval expired")]
    Expired,
}
