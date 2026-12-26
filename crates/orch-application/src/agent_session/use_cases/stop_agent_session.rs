//! [`StopAgentSessionHandler`].

use crate::agent_session::ports::{AgentSessionRepository, AgentSessionTurnRunner};
use crate::project::ports::ProjectRepository;
use crate::shared::ports::{Clock, PortError};
use orch_domain::{AgentSession, AgentSessionId, AgentSessionStatus, ProjectId};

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
    pub session: AgentSession,
}

/// Requests stop for a running session turn.
pub struct StopAgentSessionHandler<'a> {
    projects: &'a dyn ProjectRepository,
    sessions: &'a dyn AgentSessionRepository,
    runner: &'a dyn AgentSessionTurnRunner,
    clock: &'a dyn Clock,
}

impl<'a> StopAgentSessionHandler<'a> {
    /// Creates the handler.
    #[must_use]
    pub const fn new(
        projects: &'a dyn ProjectRepository,
        sessions: &'a dyn AgentSessionRepository,
        runner: &'a dyn AgentSessionTurnRunner,
        clock: &'a dyn Clock,
    ) -> Self {
        Self { projects, sessions, runner, clock }
    }

    /// Stops an in-flight turn when the session is running.
    pub async fn handle(
        &self,
        query: StopAgentSessionQuery,
    ) -> Result<StopAgentSessionOutput, PortError> {
        let project_id =
            ProjectId::new(query.project_id).map_err(|e| PortError::Validation(e.to_string()))?;
        self.projects
            .find_by_id(&project_id)
            .await?
            .ok_or_else(|| PortError::Validation("project not found".to_owned()))?;
        let session_id = AgentSessionId::new(query.session_id)
            .map_err(|e| PortError::Validation(e.to_string()))?;
        let mut session = self
            .sessions
            .get(&project_id, &session_id)
            .await?
            .ok_or_else(|| PortError::Validation("session not found".to_owned()))?;
        if session.status() == AgentSessionStatus::Running {
            self.runner.stop_turn(&session_id).await;
            let now = i64::try_from(self.clock.unix_millis())
                .map_err(|e| PortError::Repository(format!("clock millis: {e}")))?;
            session.mark_stopped(now);
            self.sessions.save(&session).await?;
        }
        Ok(StopAgentSessionOutput { session })
    }
}
