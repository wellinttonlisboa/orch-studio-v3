//! [`GetAgentSessionHandler`].

use crate::agent_run::ports::AgentRunRegistry;
use crate::agent_session::AgentSessionStanding;
use crate::agent_session::ports::AgentSessionRepository;
use crate::project::ports::ProjectRepository;
use crate::shared::ports::PortError;
use domain::{AgentSessionId, ProjectId};

/// Loads one agent session.
pub struct GetAgentSessionQuery {
    /// Registered project id.
    pub project_id: String,
    /// Session id.
    pub session_id: String,
}

/// Loaded session aggregate.
pub struct GetAgentSessionOutput {
    /// The conversation and what is happening in it.
    pub standing: AgentSessionStanding,
}

/// Loads one agent session for a project.
pub struct GetAgentSessionHandler<'a> {
    projects: &'a dyn ProjectRepository,
    sessions: &'a dyn AgentSessionRepository,
    runs: &'a dyn AgentRunRegistry,
}

impl<'a> GetAgentSessionHandler<'a> {
    /// Creates the handler.
    #[must_use]
    pub const fn new(
        projects: &'a dyn ProjectRepository,
        sessions: &'a dyn AgentSessionRepository,
        runs: &'a dyn AgentRunRegistry,
    ) -> Self {
        Self { projects, sessions, runs }
    }

    /// Returns the session when it belongs to the project.
    pub async fn handle(
        &self,
        query: GetAgentSessionQuery,
    ) -> Result<GetAgentSessionOutput, PortError> {
        let project_id = ProjectId::new(query.project_id).map_err(PortError::rejected)?;
        self.projects
            .find_by_id(&project_id)
            .await?
            .ok_or_else(|| PortError::missing("project.not_found", ""))?;
        let session_id = AgentSessionId::new(query.session_id).map_err(PortError::rejected)?;
        let session = self
            .sessions
            .get(&project_id, &session_id)
            .await?
            .ok_or_else(|| PortError::missing("session.not_found", ""))?;
        let standing = AgentSessionStanding::of(session, &project_id, self.runs).await?;
        Ok(GetAgentSessionOutput { standing })
    }
}
