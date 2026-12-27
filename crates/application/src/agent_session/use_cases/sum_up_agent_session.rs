//! [`SumUpAgentSessionHandler`].

use domain::AgentSessionMessageRole;

use crate::agent_session::{AgentSessionStanding, ConversationTurns};
use crate::shared::ports::PortError;

/// Which conversation to sum up.
pub struct SumUpAgentSessionQuery {
    /// Registered project id.
    pub project_id: String,
    /// Target session id.
    pub session_id: String,
}

/// Asks the agent to sum up what it remembers of a conversation, which gives it room to go on. The
/// person still sees every message.
pub struct SumUpAgentSessionHandler<'a> {
    turns: ConversationTurns<'a>,
}

impl<'a> SumUpAgentSessionHandler<'a> {
    /// Creates the handler.
    #[must_use]
    pub const fn new(turns: ConversationTurns<'a>) -> Self {
        Self { turns }
    }

    /// Returns as soon as the agent begins.
    pub async fn handle(
        &self,
        query: SumUpAgentSessionQuery,
    ) -> Result<AgentSessionStanding, PortError> {
        let conversation = self.turns.quiet(query.project_id, query.session_id).await?;
        let memory = conversation.session.sum_up();
        let memory = memory.ok_or_else(|| PortError::missing("session.nothing_to_sum_up", ""))?;
        let role = AgentSessionMessageRole::SumUp;
        let ask = |_: &domain::AgentSession| (String::new(), memory);
        self.turns.begin(conversation, role, role.as_str().to_owned(), ask).await
    }
}
