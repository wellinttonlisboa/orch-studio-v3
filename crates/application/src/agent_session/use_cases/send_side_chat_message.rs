//! Keeps a note beside a conversation.

use crate::agent_session::ports::{AgentSessionRepository, SideChatRepository};
use crate::shared::ports::{Clock, PortError};
use domain::{AgentSessionId, AgentSessionMessage, AgentSessionMessageRole, SideChatMessage};

/// A note that the agent does not see.
pub struct SendSideChatMessageQuery {
    /// Session id.
    pub session_id: String,
    /// User message body.
    pub content: String,
}

/// The notes as they are now.
pub struct SendSideChatMessageOutput {
    /// All notes.
    pub messages: Vec<SideChatMessage>,
}

/// Handler.
pub struct SendSideChatMessageHandler<'a> {
    sessions: &'a dyn AgentSessionRepository,
    side_chat: &'a dyn SideChatRepository,
    clock: &'a dyn Clock,
}

impl<'a> SendSideChatMessageHandler<'a> {
    /// Constructs dependencies.
    #[must_use]
    pub const fn new(
        sessions: &'a dyn AgentSessionRepository,
        side_chat: &'a dyn SideChatRepository,
        clock: &'a dyn Clock,
    ) -> Self {
        Self { sessions, side_chat, clock }
    }

    /// Stores the note.
    pub async fn handle(
        &self,
        query: SendSideChatMessageQuery,
    ) -> Result<SendSideChatMessageOutput, PortError> {
        let session_id = AgentSessionId::new(query.session_id).map_err(PortError::rejected)?;
        let _session = self
            .sessions
            .find_by_id(&session_id)
            .await?
            .ok_or_else(|| PortError::missing("session.not_found", ""))?;
        let trimmed = query.content.trim();
        if trimmed.is_empty() {
            return Err(PortError::invalid("session.empty_message", ""));
        }
        let now = i64::try_from(self.clock.unix_millis())
            .map_err(|_| PortError::Repository("clock millis out of range".into()))?;
        let user = AgentSessionMessage::new(AgentSessionMessageRole::User, trimmed.to_owned(), now)
            .map_err(PortError::rejected)?;
        self.side_chat
            .append(
                &session_id,
                &SideChatMessage {
                    role: user.role(),
                    content: user.content().to_owned(),
                    created_at_unix_ms: now,
                },
            )
            .await?;
        let messages = self.side_chat.list(&session_id).await?;
        Ok(SendSideChatMessageOutput { messages })
    }
}
