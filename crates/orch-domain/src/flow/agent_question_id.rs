//! [`AgentQuestionId`] identifier.

use super::error::FlowError;

/// Stable agent question id.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct AgentQuestionId(String);

impl AgentQuestionId {
    pub fn new(raw: impl Into<String>) -> Result<Self, FlowError> {
        let raw = raw.into();
        if raw.trim().is_empty() {
            return Err(FlowError::InvalidAgentQuestionId(raw));
        }
        Ok(Self(raw))
    }

    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}
