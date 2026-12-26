//! [`SideChatId`] — identifier for a side conversation thread.

use super::error::AgentSessionError;

/// Side chat thread id (per parent session).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct SideChatId(String);

impl SideChatId {
    /// Validates non-empty id.
    pub fn new(raw: impl Into<String>) -> Result<Self, AgentSessionError> {
        let value = raw.into();
        if value.trim().is_empty() {
            return Err(AgentSessionError::InvalidSideChatId("side chat id is empty".into()));
        }
        Ok(Self(value))
    }

    /// Borrowed token.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}
