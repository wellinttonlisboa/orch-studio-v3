//! List side chat messages.

use orch_domain::AgentSessionId;

use super::output::ListSideChatOutput;
use super::query::ListSideChatQuery;
use crate::agent_session::ports::{AgentSessionRepository, SideChatRepository};
use crate::shared::ports::PortError;

/// Handler.
pub struct ListSideChatHandler<'a> {
    sessions: &'a dyn AgentSessionRepository,
    side_chat: &'a dyn SideChatRepository,
}

impl<'a> ListSideChatHandler<'a> {
    /// Constructs dependencies.
    #[must_use]
    pub const fn new(
        sessions: &'a dyn AgentSessionRepository,
        side_chat: &'a dyn SideChatRepository,
    ) -> Self {
        Self { sessions, side_chat }
    }

    /// Lists side messages.
    pub async fn handle(&self, query: ListSideChatQuery) -> Result<ListSideChatOutput, PortError> {
        let session_id = AgentSessionId::new(query.session_id)
            .map_err(|e| PortError::Validation(e.to_string()))?;
        let _session = self
            .sessions
            .find_by_id(&session_id)
            .await?
            .ok_or_else(|| PortError::Validation("session not found".into()))?;
        let messages = self.side_chat.list(&session_id).await?;
        Ok(ListSideChatOutput { messages })
    }
}
