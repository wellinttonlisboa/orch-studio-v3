//! [`StopAgentSessionHandler`].

use crate::agent_run::ports::{AgentRunExecutor, AgentRunRegistry};
use crate::agent_session::AgentSessionStanding;
use crate::agent_session::ports::AgentSessionRepository;
use crate::project::ports::ProjectRepository;
use crate::shared::ports::{Clock, PortError};
use domain::{AgentRunOwner, AgentSessionId, AgentSessionStatus, ProjectId};

/// Stop signal for a running agent session.
pub struct StopAgentSessionQuery {
    /// Registered project id.
    pub project_id: String,
    /// Session id to stop.
    pub session_id: String,
}

/// Session after applying the stop request.
pub struct StopAgentSessionOutput {
    /// Updated session (status may be `stopped`).
    pub standing: AgentSessionStanding,
}

/// Requests stop for a running session turn.
pub struct StopAgentSessionHandler<'a> {
    projects: &'a dyn ProjectRepository,
    sessions: &'a dyn AgentSessionRepository,
    executor: &'a dyn AgentRunExecutor,
    runs: &'a dyn AgentRunRegistry,
    clock: &'a dyn Clock,
}

impl<'a> StopAgentSessionHandler<'a> {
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

    /// Stops an in-flight turn when the session is running.
    pub async fn handle(
        &self,
        query: StopAgentSessionQuery,
    ) -> Result<StopAgentSessionOutput, PortError> {
        let project_id = ProjectId::new(query.project_id).map_err(PortError::rejected)?;
        self.projects
            .find_by_id(&project_id)
            .await?
            .ok_or_else(|| PortError::missing("project.not_found", ""))?;
        let session_id = AgentSessionId::new(query.session_id).map_err(PortError::rejected)?;
        let owner = AgentRunOwner::Conversation(session_id.clone());
        if let Some(run) = self.runs.active(&project_id, &owner).await? {
            self.executor.stop(run.id()).await?;
        }
        // Read only now: the agent may have ended by itself in the meantime.
        let mut session = self
            .sessions
            .get(&project_id, &session_id)
            .await?
            .ok_or_else(|| PortError::missing("session.not_found", ""))?;
        if session.status() == AgentSessionStatus::Running {
            let now = i64::try_from(self.clock.unix_millis())
                .map_err(|e| PortError::Repository(format!("clock millis: {e}")))?;
            session.mark_stopped(now);
            self.sessions.save(&session).await?;
        }
        Ok(StopAgentSessionOutput { standing: AgentSessionStanding { session, run: None } })
    }
}
