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
        let valid = raw.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_');
        if !valid {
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_path_traversal_tokens() {
        assert!(ApprovalId::new("../approval").is_err());
        assert!(ApprovalId::new("ap/proval").is_err());
    }

    #[test]
    fn accepts_slug_tokens() {
        assert!(ApprovalId::new("approval-1_2").is_ok());
    }
}
