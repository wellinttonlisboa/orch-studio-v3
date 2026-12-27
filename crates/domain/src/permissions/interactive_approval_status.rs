//! [`InteractiveApprovalStatus`] lifecycle for interactive gates.

use super::error::PermissionsError;

/// Status of an interactive approval request.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum InteractiveApprovalStatus {
    /// Awaiting human decision.
    Pending,
    /// Approved (once or for session).
    Approved,
    /// Explicitly denied.
    Denied,
    /// Timed out without decision.
    Expired,
}

impl InteractiveApprovalStatus {
    /// Stable API token.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Pending => "pending",
            Self::Approved => "approved",
            Self::Denied => "denied",
            Self::Expired => "expired",
        }
    }

    /// Parses a stable API token.
    pub fn from_str_token(raw: &str) -> Result<Self, PermissionsError> {
        match raw {
            "pending" => Ok(Self::Pending),
            "approved" => Ok(Self::Approved),
            "denied" => Ok(Self::Denied),
            "expired" => Ok(Self::Expired),
            other => Err(PermissionsError::InvalidApprovalStatus(other.to_owned())),
        }
    }
}
