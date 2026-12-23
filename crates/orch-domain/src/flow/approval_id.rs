//! [`ApprovalId`] identifier.

use super::error::FlowError;

/// Stable approval request id.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct ApprovalId(String);

impl ApprovalId {
    /// Validates and constructs an id.
    pub fn new(raw: impl Into<String>) -> Result<Self, FlowError> {
        let raw = raw.into();
        if raw.trim().is_empty() {
            return Err(FlowError::InvalidApprovalId(raw));
        }
        Ok(Self(raw))
    }

    /// Approval id token.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}
