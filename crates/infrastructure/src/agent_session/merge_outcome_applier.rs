//! [`MergeOutcomeApplier`].

use std::sync::Arc;

use application::agent_run::ports::{AgentRunOutcome, AgentRunOutcomeApplier};
use application::agent_session::ports::{AgentSessionRepository, MergeWorks};
use application::project::ports::ProjectRepository;
use application::shared::ports::PortError;
use async_trait::async_trait;
use domain::{AgentRunOwner, AgentRunStatus, AgentSessionMessageRole};
use tracing::warn;

use super::merge_blocks::merge_blocks;

/// Takes what an agent proposed for the conflicts of a copy out of its answer, after the answer is
/// in the conversation.
pub struct MergeOutcomeApplier {
    /// Puts the answer in the conversation.
    pub inner: Arc<dyn AgentRunOutcomeApplier>,
    /// Where the copies come from.
    pub projects: Arc<dyn ProjectRepository>,
    /// Tells which answers were asked for this.
    pub sessions: Arc<dyn AgentSessionRepository>,
    /// What was decided.
    pub works: Arc<dyn MergeWorks>,
}

impl MergeOutcomeApplier {
    async fn take(&self, outcome: &AgentRunOutcome) -> Result<(), PortError> {
        let run = &outcome.record.snapshot;
        let AgentRunOwner::Conversation(id) = run.owner() else { return Ok(()) };
        if run.status() != AgentRunStatus::Completed {
            return Ok(());
        }
        let Some(session) = self.sessions.get(&outcome.project_id, id).await? else {
            return Ok(());
        };
        let mut messages = session.messages().iter();
        let asked = messages.any(|own| {
            own.role() == AgentSessionMessageRole::Merge && own.run_id() == Some(run.id())
        });
        let Some(copy) = session.copy().filter(|_| asked) else { return Ok(()) };
        let project = self.projects.find_by_id(&outcome.project_id).await?;
        let Some(project) = project else { return Ok(()) };
        let proposals = merge_blocks(&outcome.record.log.answer_text());
        let change = Box::new(move |work: &mut domain::MergeWork| work.propose(proposals));
        self.works.change(project.path(), copy, change).await.map(|_| ())
    }
}

#[async_trait]
impl AgentRunOutcomeApplier for MergeOutcomeApplier {
    async fn apply(&self, outcome: &AgentRunOutcome) -> Result<(), PortError> {
        self.inner.apply(outcome).await?;
        // The answer is in the conversation, whatever happens to the proposals.
        if let Err(error) = self.take(outcome).await {
            warn!(%error, "what an agent proposed for a merge was not taken in");
        }
        Ok(())
    }
}
