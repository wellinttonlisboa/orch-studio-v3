//! [`AgentSessionMessage`] transcript row.

use super::agent_session_message_role::AgentSessionMessageRole;
use super::error::AgentSessionError;

/// One message in a free-form agent session transcript.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AgentSessionMessage {
    role: AgentSessionMessageRole,
    content: String,
    created_at_unix_ms: i64,
}

impl AgentSessionMessage {
    /// Constructs a transcript row.
    pub fn new(
        role: AgentSessionMessageRole,
        content: impl Into<String>,
        created_at_unix_ms: i64,
    ) -> Result<Self, AgentSessionError> {
        let content = content.into();
        if content.trim().is_empty() {
            return Err(AgentSessionError::InvalidMessageContent);
        }
        Ok(Self { role, content, created_at_unix_ms })
    }

    /// Speaker role.
    #[must_use]
    pub const fn role(&self) -> AgentSessionMessageRole {
        self.role
    }

    /// Message body.
    #[must_use]
    pub fn content(&self) -> &str {
        &self.content
    }

    /// When the message was recorded (Unix ms).
    #[must_use]
    pub const fn created_at_unix_ms(&self) -> i64 {
        self.created_at_unix_ms
    }
}
