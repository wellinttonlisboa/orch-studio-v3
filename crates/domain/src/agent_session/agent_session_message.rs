//! [`AgentSessionMessage`] transcript row.

use super::agent_session_message_role::AgentSessionMessageRole;
use super::error::AgentSessionError;
use crate::agent_run::AgentRunId;

/// One message in a free-form agent session transcript.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AgentSessionMessage {
    role: AgentSessionMessageRole,
    content: String,
    created_at_unix_ms: i64,
    run_id: Option<AgentRunId>,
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
        Ok(Self { role, content, created_at_unix_ms, run_id: None })
    }

    /// Names the run that this message began, or that answered with it.
    #[must_use]
    pub fn of_run(mut self, run_id: Option<AgentRunId>) -> Self {
        self.run_id = run_id;
        self
    }

    /// The run that this message began, or that answered with it.
    #[must_use]
    pub const fn run_id(&self) -> Option<&AgentRunId> {
        self.run_id.as_ref()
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
