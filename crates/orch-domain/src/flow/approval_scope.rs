//! [`ApprovalScope`] describes what an approval unlocks.

use super::error::FlowError;

/// Human-described scope for an approval (machine token + label).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ApprovalScope {
    token: String,
    label: String,
}

impl ApprovalScope {
    /// Creates a scope.
    pub fn new(token: impl Into<String>, label: impl Into<String>) -> Result<Self, FlowError> {
        let token = token.into();
        if token.trim().is_empty() {
            return Err(FlowError::InvalidApprovalScope(token));
        }
        Ok(Self { token, label: label.into() })
    }

    /// Machine scope token.
    #[must_use]
    pub fn token(&self) -> &str {
        &self.token
    }

    /// Human-readable scope label.
    #[must_use]
    pub fn label(&self) -> &str {
        &self.label
    }
}
