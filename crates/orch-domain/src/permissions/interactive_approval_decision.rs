//! [`InteractiveApprovalDecision`] records how a human resolved a gate.

use super::error::PermissionsError;

/// Human resolution for a pending interactive approval.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum InteractiveApprovalDecision {
    /// Allow this single action.
    ApproveOnce,
    /// Allow this action class for the current session.
    ApproveForSession,
    /// Reject the action.
    Deny,
}

impl InteractiveApprovalDecision {
    /// Stable API token.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::ApproveOnce => "approve_once",
            Self::ApproveForSession => "approve_for_session",
            Self::Deny => "deny",
        }
    }

    /// Parses a stable API token.
    pub fn from_str_token(raw: &str) -> Result<Self, PermissionsError> {
        match raw {
            "approve_once" => Ok(Self::ApproveOnce),
            "approve_for_session" => Ok(Self::ApproveForSession),
            "deny" => Ok(Self::Deny),
            other => Err(PermissionsError::InvalidApprovalDecision(other.to_owned())),
        }
    }
}
