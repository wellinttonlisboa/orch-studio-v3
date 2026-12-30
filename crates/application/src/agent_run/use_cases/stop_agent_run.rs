//! Stops a run, whether it is of a card or of a conversation.

use domain::{AgentRunId, AgentRunOwner, AgentRunSnapshot, AgentSessionStatus, ProjectId};

use crate::agent_run::ports::{AgentRunExecutor, AgentRunRegistry};
use crate::agent_session::ports::AgentSessionRepository;
use crate::project::ports::ProjectRepository;
use crate::shared::ports::{Clock, PortError};

/// Which run to stop.
pub struct StopAgentRunQuery {
    /// Registered project id.
    pub project_id: String,
    /// Run id.
    pub run_id: String,
}

/// The run after the stop was asked.
pub struct StopAgentRunOutput {
    /// Snapshot of the run.
    pub snapshot: AgentRunSnapshot,
}

/// Stops the run of a card or of a conversation.
pub struct StopAgentRunHandler<'a> {
    projects: &'a dyn ProjectRepository,
    sessions: &'a dyn AgentSessionRepository,
    executor: &'a dyn AgentRunExecutor,
    runs: &'a dyn AgentRunRegistry,
    clock: &'a dyn Clock,
}

impl<'a> StopAgentRunHandler<'a> {
    /// Creates the handler.
    #[must_use]
    pub const fn new(
        projects: &'a dyn ProjectRepository,
        sessions: &'a dyn AgentSessionRepository,
        executor: &'a dyn AgentRunExecutor,
        runs: &'a dyn AgentRunRegistry,
        clock: &'a dyn Clock,
    ) -> Self {
        Self { projects, sessions, executor, runs, clock }
    }

    /// Stops the run. A conversation that was running is marked stopped.
    pub async fn handle(&self, query: StopAgentRunQuery) -> Result<StopAgentRunOutput, PortError> {
        let project_id = ProjectId::new(query.project_id).map_err(PortError::rejected)?;
        self.projects
            .find_by_id(&project_id)
            .await?
            .ok_or_else(|| PortError::missing("project.not_found", ""))?;
        let run_id = AgentRunId::new(query.run_id).map_err(PortError::rejected)?;
        let snapshot = self
            .runs
            .get(&project_id, &run_id)
            .await?
            .ok_or_else(|| PortError::missing("agent.run_not_found", ""))?;
        self.executor.stop(snapshot.id()).await?;
        if let AgentRunOwner::Conversation(session_id) = snapshot.owner()
            && let Some(mut session) = self.sessions.get(&project_id, session_id).await?
            && session.status() == AgentSessionStatus::Running
        {
            let now = i64::try_from(self.clock.unix_millis())
                .map_err(|e| PortError::Repository(format!("clock millis: {e}")))?;
            session.mark_stopped(now);
            self.sessions.save(&session).await?;
        }
        let snapshot = self.runs.get(&project_id, &run_id).await?.unwrap_or(snapshot);
        Ok(StopAgentRunOutput { snapshot })
    }
}
