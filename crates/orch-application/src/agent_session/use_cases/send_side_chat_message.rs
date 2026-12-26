//! Send side chat message.

use crate::agent_session::ports::{AgentSessionRepository, SideChatRepository};
use crate::shared::ports::{Clock, PortError};
use orch_domain::{AgentSessionId, AgentSessionMessage, AgentSessionMessageRole, SideChatMessage};

/// Appends a user side message (does not mutate main session).
pub struct SendSideChatMessageQuery {
    /// Session id.
    pub session_id: String,
    /// User message body.
    pub content: String,
}

/// Updated side thread tail.
pub struct SendSideChatMessageOutput {
    /// All side messages including echo.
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

    /// Stores user side message and lightweight assistant ack.
    pub async fn handle(
        &self,
        query: SendSideChatMessageQuery,
    ) -> Result<SendSideChatMessageOutput, PortError> {
        let session_id = AgentSessionId::new(query.session_id)
            .map_err(|e| PortError::Validation(e.to_string()))?;
        let _session = self
            .sessions
            .find_by_id(&session_id)
            .await?
            .ok_or_else(|| PortError::Validation("session not found".into()))?;
        let trimmed = query.content.trim();
        if trimmed.is_empty() {
            return Err(PortError::Validation("side message is empty".into()));
        }
        let now = i64::try_from(self.clock.unix_millis())
            .map_err(|_| PortError::Repository("clock millis out of range".into()))?;
        let user = AgentSessionMessage::new(AgentSessionMessageRole::User, trimmed.to_owned(), now)
            .map_err(|e| PortError::Validation(e.to_string()))?;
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
        let ack_at = now + 1;
        let ack = AgentSessionMessage::new(
            AgentSessionMessageRole::Assistant,
            String::from("Acknowledged (side thread)."),
            ack_at,
        )
        .map_err(|e| PortError::Validation(e.to_string()))?;
        self.side_chat
            .append(
                &session_id,
                &SideChatMessage {
                    role: ack.role(),
                    content: ack.content().to_owned(),
                    created_at_unix_ms: ack_at,
                },
            )
            .await?;
        let messages = self.side_chat.list(&session_id).await?;
        Ok(SendSideChatMessageOutput { messages })
    }
}
