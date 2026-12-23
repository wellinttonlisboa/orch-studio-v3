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
        Ok(Self(raw))
    }

    /// Question id token.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}
