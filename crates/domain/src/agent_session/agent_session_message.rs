//! [`AgentSessionMessage`] transcript row.

use super::agent_session_message_role::AgentSessionMessageRole;
use super::error::AgentSessionError;
use super::message_attachment::MessageAttachment;
use crate::agent_run::AgentRunId;
use crate::knowledge::RecalledPiece;

/// One message in a free-form agent session transcript.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AgentSessionMessage {
    role: AgentSessionMessageRole,
    content: String,
    created_at_unix_ms: i64,
    run_id: Option<AgentRunId>,
    attachments: Vec<MessageAttachment>,
    recalled: Vec<RecalledPiece>,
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
        let (attachments, recalled) = (Vec::new(), Vec::new());
        Ok(Self { role, content, created_at_unix_ms, run_id: None, attachments, recalled })
    }

    /// Names the run that this message began, or that answered with it.
    #[must_use]
    pub fn of_run(mut self, run_id: Option<AgentRunId>) -> Self {
        self.run_id = run_id;
        self
    }

    /// Puts what the person attached beside the words.
    #[must_use]
    pub fn with(mut self, attachments: Vec<MessageAttachment>) -> Self {
        self.attachments = attachments;
        self
    }

    /// Keeps what the agent was reminded of with it.
    #[must_use]
    pub fn recalling(mut self, recalled: Vec<RecalledPiece>) -> Self {
        self.recalled = recalled;
        self
    }

    /// What the agent was reminded of with it.
    #[must_use]
    pub fn recalled(&self) -> &[RecalledPiece] {
        &self.recalled
    }

    /// What the person attached.
    #[must_use]
    pub fn attachments(&self) -> &[MessageAttachment] {
        &self.attachments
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
