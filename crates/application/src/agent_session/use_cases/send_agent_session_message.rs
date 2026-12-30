//! [`SendAgentSessionMessageHandler`].

use domain::{AgentSession, AgentSessionMessageRole, PermissionCeiling};

use crate::agent_session::conversation_turns::{TurnMessage, WhileWorking};
use crate::agent_session::new_attachment::keep_attachments;
use crate::agent_session::{ConversationTurns, NewAttachment};
use crate::shared::ports::PortError;

/// User message submitted to an agent session.
pub struct SendAgentSessionMessageQuery {
    /// Registered project id.
    pub project_id: String,
    /// Target session id.
    pub session_id: String,
    /// User prompt text.
    pub content: String,
    /// What comes with it.
    pub attachments: Vec<NewAttachment>,
    /// CLI from this message on; the one of the conversation when none is given.
    pub provider_slug: Option<String>,
    /// What the agent may do from this message on; the same as before when none is given.
    pub permission_ceiling: Option<String>,
    /// Model from this message on; the same as before when none is given.
    pub model_id: Option<String>,
    /// Effort from this message on; the same as before when none is given.
    pub reasoning_effort: Option<String>,
}

/// Conversation text sent to a CLI that does not know it; some take it as one argument, and Linux
/// caps an argument at 128 KiB.
pub(super) const MAX_CONVERSATION_CHARS: usize = 30_000;

/// Appends a message and starts the agent that answers it.
pub struct SendAgentSessionMessageHandler<'a> {
    turns: ConversationTurns<'a>,
}

impl<'a> SendAgentSessionMessageHandler<'a> {
    /// Creates the handler.
    #[must_use]
    pub const fn new(turns: ConversationTurns<'a>) -> Self {
        Self { turns }
    }

    /// Returns as soon as the agent begins. Its answer comes to the conversation when it ends.
    pub async fn handle(&self, query: SendAgentSessionMessageQuery) -> Result<(), PortError> {
        let working = WhileWorking::Refuse;
        let mut conversation =
            self.turns.quiet(query.project_id, query.session_id, working).await?;
        if let Some(provider_slug) = query.provider_slug {
            conversation.session.work_with(provider_slug).map_err(PortError::rejected)?;
        }
        if let Some(ceiling) = query.permission_ceiling {
            let ceiling = PermissionCeiling::from_str_token(&ceiling);
            conversation.session.allow(ceiling.map_err(PortError::rejected)?);
        }
        if query.model_id.is_some() || query.reasoning_effort.is_some() {
            conversation.session.choose(query.model_id, query.reasoning_effort);
        }
        let store = self.turns.attachments.store;
        let id = conversation.session.id();
        let attachments = keep_attachments(store, id, query.attachments).await?;
        let message = TurnMessage {
            attachments,
            role: AgentSessionMessageRole::User,
            content: query.content,
            ceiling: None,
            queued_id: None,
        };
        let ask = |session: &AgentSession| session.next_turn(MAX_CONVERSATION_CHARS);
        self.turns.begin(conversation, message, ask).await
    }
}
