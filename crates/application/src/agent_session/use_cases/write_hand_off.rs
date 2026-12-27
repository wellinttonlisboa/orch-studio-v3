//! [`WriteHandOffHandler`].

use domain::{AgentSession, AgentSessionMessageRole, HAND_OFF_REQUEST, PermissionCeiling};

use super::send_agent_session_message::MAX_CONVERSATION_CHARS;
use crate::agent_session::ConversationTurns;
use crate::agent_session::conversation_turns::{TurnMessage, WhileWorking};
use crate::shared::ports::PortError;

/// Which conversation goes on in another one.
pub struct WriteHandOffQuery {
    /// Registered project id.
    pub project_id: String,
    /// Target session id.
    pub session_id: String,
}

/// Asks the agent of a conversation for the summary that another one begins with. It comes as an
/// answer in the conversation.
pub struct WriteHandOffHandler<'a> {
    turns: ConversationTurns<'a>,
}

impl<'a> WriteHandOffHandler<'a> {
    /// Creates the handler.
    #[must_use]
    pub const fn new(turns: ConversationTurns<'a>) -> Self {
        Self { turns }
    }

    /// Returns as soon as the agent begins. Whatever the person allows it, now it only reads.
    pub async fn handle(&self, query: WriteHandOffQuery) -> Result<(), PortError> {
        let working = WhileWorking::Refuse;
        let conversation = self.turns.quiet(query.project_id, query.session_id, working).await?;
        if conversation.session.messages().is_empty() {
            return Err(PortError::missing("session.nothing_to_sum_up", ""));
        }
        let message = TurnMessage {
            role: AgentSessionMessageRole::HandOff,
            content: HAND_OFF_REQUEST.to_owned(),
            attachments: Vec::new(),
            ceiling: Some(PermissionCeiling::ReadOnly),
            queued_id: None,
        };
        let ask = |session: &AgentSession| session.next_turn(MAX_CONVERSATION_CHARS);
        self.turns.begin(conversation, message, ask).await
    }
}
