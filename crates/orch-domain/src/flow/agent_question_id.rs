//! [`AgentQuestionId`] identifier.

use super::error::FlowError;

/// Stable agent question id.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct AgentQuestionId(String);

impl AgentQuestionId {
    /// Validates and constructs an id.
    pub fn new(raw: impl Into<String>) -> Result<Self, FlowError> {
        let raw = raw.into();
        if raw.trim().is_empty() {
            return Err(FlowError::InvalidAgentQuestionId(raw));
        }
        let valid = raw.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_');
        if !valid {
            return Err(FlowError::InvalidAgentQuestionId(raw));
        }
        Ok(Self(raw))
    }

    /// Question id token.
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
        assert!(AgentQuestionId::new("..\\question").is_err());
    }
}
