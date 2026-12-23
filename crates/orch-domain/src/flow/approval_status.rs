//! [`ApprovalStatus`] lifecycle.

use super::error::FlowError;

/// Approval / grant lifecycle.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ApprovalStatus {
    /// Awaiting decision.
    Pending,
    /// Approved grant active.
    Approved,
    /// Request denied.
    Denied,
    /// Previously approved grant revoked.
    Revoked,
}

impl ApprovalStatus {
    /// Stable wire token.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Pending => "pending",
            Self::Approved => "approved",
            Self::Denied => "denied",
            Self::Revoked => "revoked",
        }
    }

    /// Parses a persisted status token.
    pub fn from_str_token(raw: &str) -> Result<Self, FlowError> {
        match raw {
            "pending" => Ok(Self::Pending),
            "approved" => Ok(Self::Approved),
            "denied" => Ok(Self::Denied),
            "revoked" => Ok(Self::Revoked),
            other => Err(FlowError::InvalidApprovalStatus(other.to_owned())),
        }
    }
}
