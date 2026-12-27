//! [`AgentSessionId`] identifier.

use super::error::AgentSessionError;

/// Stable id for a persisted free-form agent session.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct AgentSessionId(String);

impl AgentSessionId {
    /// Validates and constructs a session id (`[a-zA-Z0-9_-]`).
    pub fn new(raw: impl Into<String>) -> Result<Self, AgentSessionError> {
        let raw = raw.into();
        if raw.trim().is_empty() {
            return Err(AgentSessionError::InvalidSessionId(raw));
        }
        let valid = raw.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_');
        if !valid {
            return Err(AgentSessionError::InvalidSessionId(raw));
        }
        Ok(Self(raw))
    }

    /// Session id token.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}
