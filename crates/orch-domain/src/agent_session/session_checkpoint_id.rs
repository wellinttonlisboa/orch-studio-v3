//! [`SessionCheckpointId`] value object.

use super::error::AgentSessionError;

/// Opaque checkpoint identifier.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct SessionCheckpointId(String);

impl SessionCheckpointId {
    /// Validates non-empty id.
    pub fn new(raw: impl Into<String>) -> Result<Self, AgentSessionError> {
        let value = raw.into();
        if value.trim().is_empty() {
            return Err(AgentSessionError::InvalidCheckpointId("checkpoint id is empty".into()));
        }
        Ok(Self(value))
    }

    /// Borrowed token.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}
