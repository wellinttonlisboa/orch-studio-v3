//! [`ConversationRunOutcomeApplier`].

use std::sync::Arc;

use application::agent_run::ports::{AgentRunOutcome, AgentRunOutcomeApplier};
use application::agent_session::ports::AgentSessionRepository;
use application::shared::ports::{Clock, PortError, domain_unix_ms};
use async_trait::async_trait;
use domain::{AgentRunOwner, AgentRunStatus, AgentSessionMessage, AgentSessionMessageRole};

/// Puts the answer of an agent in its conversation.
pub struct ConversationRunOutcomeApplier {
    sessions: Arc<dyn AgentSessionRepository>,
    clock: Arc<dyn Clock>,
}

impl ConversationRunOutcomeApplier {
    #[must_use]
    pub fn new(sessions: Arc<dyn AgentSessionRepository>, clock: Arc<dyn Clock>) -> Self {
        Self { sessions, clock }
    }
}

#[async_trait]
impl AgentRunOutcomeApplier for ConversationRunOutcomeApplier {
    async fn apply(&self, outcome: &AgentRunOutcome) -> Result<(), PortError> {
        let run = &outcome.record.snapshot;
        let AgentRunOwner::Conversation(id) = run.owner() else { return Ok(()) };
        // A conversation removed in the meantime needs no answer.
        let Some(mut session) = self.sessions.get(&outcome.project_id, id).await? else {
            return Ok(());
        };
        let now = domain_unix_ms(self.clock.as_ref())?;
        let answer = outcome.record.log.answer_text();
        if !answer.trim().is_empty() {
            let message = AgentSessionMessage::new(AgentSessionMessageRole::Assistant, answer, now)
                .map_err(PortError::rejected)?;
            session.messages_mut().push(message.of_run(Some(run.id().clone())));
        }
        if run.status() == AgentRunStatus::Failed {
            session.mark_failed(now);
        } else {
            session.mark_idle(now);
        }
        self.sessions.save(&session).await
    }
}
