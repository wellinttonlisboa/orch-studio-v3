//! [`AgentRunId`] identifier.

use thiserror::Error;

/// Opaque agent run identifier.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct AgentRunId(String);

/// Validation errors for run ids.
#[derive(Debug, Error, Clone, PartialEq, Eq)]
#[error("invalid agent run id: {0}")]
pub struct InvalidAgentRunId(String);

impl AgentRunId {
    /// Creates an id from raw text.
    pub fn new(raw: impl Into<String>) -> Result<Self, InvalidAgentRunId> {
        let raw = raw.into();
        let trimmed = raw.trim();
        if trimmed.is_empty() || trimmed.len() > 128 {
            return Err(InvalidAgentRunId(raw));
        }
        if trimmed.contains('/') || trimmed.contains('\\') || trimmed.contains("..") {
            return Err(InvalidAgentRunId(raw));
        }
        Ok(Self(trimmed.to_owned()))
    }

    /// Stable string form.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}
