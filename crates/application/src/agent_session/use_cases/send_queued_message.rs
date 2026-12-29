//! [`SendQueuedMessageHandler`].

use domain::{
    AgentSession, AgentSessionMessage, AgentSessionMessageRole, AgentSessionStatus, QueuedMessage,
};

use super::send_agent_session_message::MAX_CONVERSATION_CHARS;
use crate::agent_session::ConversationTurns;
use crate::agent_session::conversation_turns::{QuietConversation, TurnMessage, WhileWorking};
use crate::shared::ports::PortError;

/// A conversation, and which of its messages goes now.
pub struct SendQueuedMessageQuery {
    /// Registered project id.
    pub project_id: String,
    /// Target session id.
    pub session_id: String,
    /// The message that a person sends before the others.
    pub message_id: String,
}

/// Sends the messages that wait in a conversation.
pub struct SendQueuedMessageHandler<'a> {
    turns: ConversationTurns<'a>,
}

impl<'a> SendQueuedMessageHandler<'a> {
    /// Creates the handler.
    #[must_use]
    pub const fn new(turns: ConversationTurns<'a>) -> Self {
        Self { turns }
    }

    /// Sends the one that a person picked. The agent stops what it is doing.
    pub async fn handle(&self, query: SendQueuedMessageQuery) -> Result<(), PortError> {
        let working = WhileWorking::Stop;
        let conversation = self.turns.quiet(query.project_id, query.session_id, working).await?;
        let queue = self.turns.queue.of(conversation.session.id()).await?;
        let message = queue.into_iter().find(|own| own.id() == query.message_id);
        let gone = || PortError::missing("session.queued_message_gone", "");
        self.send(conversation, message.ok_or_else(gone)?).await
    }

    /// Sends the next one, if the last answer went well. After a failure, or when a person stopped
    /// the agent, the queue waits for the person.
    pub async fn advance(&self, project_id: String, session_id: String) -> Result<(), PortError> {
        let conversation = self.turns.quiet(project_id, session_id, WhileWorking::Refuse).await?;
        let asked = conversation.session.messages().iter().map(AgentSessionMessage::role);
        let mut asked = asked.filter(|role| {
            use AgentSessionMessageRole::{Assistant, Learn, Merge};
            ![Assistant, Learn, Merge].contains(role)
        });
        // The work goes on in another conversation, so nothing more happens here by itself.
        let hands_off = asked.next_back() == Some(AgentSessionMessageRole::HandOff);
        if conversation.session.status() != AgentSessionStatus::Idle || hands_off {
            return Ok(());
        }
        let queue = self.turns.queue.of(conversation.session.id()).await?;
        match queue.into_iter().next() {
            Some(message) => self.send(conversation, message).await,
            None => Ok(()),
        }
    }

    async fn send(
        &self,
        mut conversation: QuietConversation,
        message: QueuedMessage,
    ) -> Result<(), PortError> {
        let session = &mut conversation.session;
        session.work_with(message.provider_slug().to_owned()).map_err(PortError::rejected)?;
        session.allow(message.permission_ceiling());
        let ask = |session: &AgentSession| session.next_turn(MAX_CONVERSATION_CHARS);
        let message = TurnMessage {
            role: AgentSessionMessageRole::User,
            content: message.content().to_owned(),
            attachments: message.attachments().to_vec(),
            ceiling: None,
            queued_id: Some(message.id().to_owned()),
        };
        self.turns.begin(conversation, message, ask).await
    }
}
