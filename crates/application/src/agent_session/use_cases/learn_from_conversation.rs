//! [`LearnFromConversationHandler`].

use domain::{
    AgentRunOwner, AgentSession, AgentSessionMessageRole, AgentSessionStatus, ContextWindow,
    LearnMode, PermissionCeiling,
};

use super::send_agent_session_message::MAX_CONVERSATION_CHARS;
use crate::agent_run::AgentRunSummary;
use crate::agent_run::ports::AgentRunHistory;
use crate::agent_session::ConversationTurns;
use crate::agent_session::conversation_turns::{QuietConversation, TurnMessage, WhileWorking};
use crate::knowledge::services::{Learning, MOST_OF_CONVERSATION};
use crate::shared::ports::PortError;

/// Asks the agent of a conversation what is worth to know the next time. The answer goes to the
/// memory of the project when the run ends.
pub struct LearnFromConversationHandler<'a> {
    turns: ConversationTurns<'a>,
    learning: Learning<'a>,
    history: &'a dyn AgentRunHistory,
}

impl<'a> LearnFromConversationHandler<'a> {
    /// Creates the handler.
    #[must_use]
    pub const fn new(
        turns: ConversationTurns<'a>,
        learning: Learning<'a>,
        history: &'a dyn AgentRunHistory,
    ) -> Self {
        Self { turns, learning, history }
    }

    /// Because a person asked, whatever the choices say.
    pub async fn handle(&self, project_id: String, session_id: String) -> Result<(), PortError> {
        let conversation = self.turns.quiet(project_id, session_id, WhileWorking::Refuse).await?;
        if conversation.session.messages().is_empty() {
            return Err(PortError::missing("session.nothing_to_learn", ""));
        }
        self.begin(conversation).await
    }

    /// When the agent soon forgets, once each time that its memory fills. Says if it began.
    pub async fn when_full(
        &self,
        project_id: String,
        session_id: String,
    ) -> Result<bool, PortError> {
        let conversation = self.turns.quiet(project_id, session_id, WhileWorking::Refuse).await?;
        if !self.is_full(&conversation.session).await? {
            return Ok(false);
        }
        self.begin(conversation).await.map(|()| true)
    }

    /// Whether to ask now, by the choices of the person and by what the runs told.
    async fn is_full(&self, session: &AgentSession) -> Result<bool, PortError> {
        let ended_well = session.status() == AgentSessionStatus::Idle;
        if !ended_well || self.learning.mode(session.project_id()).await? == LearnMode::Never {
            return Ok(false);
        }
        let owner = AgentRunOwner::Conversation(session.id().clone());
        let runs = self.history.list(session.project_id(), &owner).await?;
        Ok(is_time(session, &runs))
    }

    /// Whatever the person allows it, now it only reads.
    async fn begin(&self, conversation: QuietConversation) -> Result<(), PortError> {
        let project_id = conversation.session.project_id();
        let message = TurnMessage {
            role: AgentSessionMessageRole::Learn,
            content: self.learning.request(project_id, MOST_OF_CONVERSATION).await?,
            attachments: Vec::new(),
            ceiling: Some(PermissionCeiling::ReadOnly),
            queued_id: None,
        };
        let ask = |session: &AgentSession| session.next_turn(MAX_CONVERSATION_CHARS);
        self.turns.begin(conversation, message, ask).await
    }
}

/// `runs` come newest first. Some CLIs only tell the size of the memory in some runs.
fn is_time(session: &AgentSession, runs: &[AgentRunSummary]) -> bool {
    let messages = session.messages();
    let asked = messages.iter().rfind(|own| own.role() != AgentSessionMessageRole::Assistant);
    // After a summary there is room, and after a hand-off the work goes on elsewhere.
    if asked.is_none_or(|own| own.role() != AgentSessionMessageRole::User) {
        return false;
    }
    let own = |run: &&AgentRunSummary| run.snapshot.provider_slug() == session.provider_slug();
    let own: Vec<_> = runs.iter().filter(own).collect();
    let size = own.iter().find_map(|run| run.context.and_then(|context| context.size_tokens));
    let is_full = |context: ContextWindow| {
        ContextWindow { size_tokens: context.size_tokens.or(size), ..context }.is_nearly_full()
    };
    let learned = messages.iter().rfind(|own| own.role() == AgentSessionMessageRole::Learn);
    let learned = learned.and_then(|own| own.run_id());
    let since = own.iter().take_while(|run| Some(run.snapshot.id()) != learned);
    let mut since = since.filter_map(|run| run.context.map(is_full));
    // Since the last time, it had room at some moment.
    since.next() == Some(true) && (learned.is_none() || since.any(|full| !full))
}
