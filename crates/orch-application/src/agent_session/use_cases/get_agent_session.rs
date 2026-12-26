//! [`GetAgentSessionHandler`].

use crate::agent_session::ports::AgentSessionRepository;
use crate::project::ports::ProjectRepository;
use crate::shared::ports::PortError;
use orch_domain::{AgentSession, AgentSessionId, ProjectId};

/// Loads one agent session.
pub struct GetAgentSessionQuery {
    /// Registered project id.
    pub project_id: String,
    /// Session id.
    pub session_id: String,
}

/// Loaded session aggregate.
pub struct GetAgentSessionOutput {
    /// Session document.
    pub session: AgentSession,
}

/// Loads one agent session for a project.
pub struct GetAgentSessionHandler<'a> {
    projects: &'a dyn ProjectRepository,
    sessions: &'a dyn AgentSessionRepository,
}

impl<'a> GetAgentSessionHandler<'a> {
    /// Creates the handler.
    #[must_use]
    pub const fn new(
        projects: &'a dyn ProjectRepository,
        sessions: &'a dyn AgentSessionRepository,
    ) -> Self {
        Self { projects, sessions }
    }

    /// Returns the session when it belongs to the project.
    pub async fn handle(
        &self,
        query: GetAgentSessionQuery,
    ) -> Result<GetAgentSessionOutput, PortError> {
        let project_id =
            ProjectId::new(query.project_id).map_err(|e| PortError::Validation(e.to_string()))?;
        self.projects
            .find_by_id(&project_id)
            .await?
            .ok_or_else(|| PortError::Validation("project not found".to_owned()))?;
        let session_id = AgentSessionId::new(query.session_id)
            .map_err(|e| PortError::Validation(e.to_string()))?;
        let session = self
            .sessions
            .get(&project_id, &session_id)
            .await?
            .ok_or_else(|| PortError::Validation("session not found".to_owned()))?;
        Ok(GetAgentSessionOutput { session })
    }
}
