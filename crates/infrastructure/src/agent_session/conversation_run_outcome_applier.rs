//! [`ConversationRunOutcomeApplier`].

use std::sync::Arc;

use application::agent_run::ports::{AgentRunOutcome, AgentRunOutcomeApplier};
use application::agent_session::ports::AgentSessionRepository;
use application::shared::ports::{Clock, PortError, domain_unix_ms};
use async_trait::async_trait;
use domain::{
    AgentRunOwner, AgentRunRecord, AgentRunStatus, AgentSession, AgentSessionMessage,
    AgentSessionMessageRole, CliSession,
};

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
        let kept = kept_by_cli(&outcome.record, &session);
        session.keep_cli_session(run.provider_slug(), kept);
        if run.status() == AgentRunStatus::Failed {
            session.mark_failed(now);
        } else {
            session.mark_idle(now);
        }
        self.sessions.save(&session).await
    }
}

/// What the CLI keeps after a run. Nothing when it did not even say which session it was: the next
/// message then tells it everything again.
fn kept_by_cli(record: &AgentRunRecord, session: &AgentSession) -> Option<CliSession> {
    let (id, sums_up) = record.log.session.clone()?;
    let provider_slug = record.snapshot.provider_slug().to_owned();
    let before = session.cli_sessions().iter().find(|own| own.id == id);
    let before = before.map_or(0, |own| own.cost_micro_usd);
    Some(CliSession {
        provider_slug,
        id,
        known_messages: session.messages().len(),
        cost_micro_usd: before + micro_usd(record.log.usage.cost_usd.unwrap_or_default()),
        sums_up,
    })
}

/// Nobody spends enough in a conversation for the number not to fit.
#[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
fn micro_usd(cost_usd: f64) -> u64 {
    (cost_usd.max(0.0) * 1_000_000.0).round() as u64
}
