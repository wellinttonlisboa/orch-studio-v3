//! [`DeleteAgentSessionHandler`].

use crate::agent_session::ports::AgentSessionRepository;
use crate::project::ports::ProjectRepository;
use crate::shared::ports::PortError;
use orch_domain::{AgentSessionId, ProjectId};

/// Deletes one agent session for a project.
pub struct DeleteAgentSessionQuery {
    /// Registered project id.
    pub project_id: String,
    /// Session id to delete.
    pub session_id: String,
}

/// Removes a persisted agent session.
pub struct DeleteAgentSessionHandler<'a> {
    projects: &'a dyn ProjectRepository,
    sessions: &'a dyn AgentSessionRepository,
}

impl<'a> DeleteAgentSessionHandler<'a> {
    /// Creates the handler.
    #[must_use]
    pub const fn new(
        projects: &'a dyn ProjectRepository,
        sessions: &'a dyn AgentSessionRepository,
    ) -> Self {
        Self { projects, sessions }
    }

    /// Deletes the session when it belongs to the project.
    pub async fn handle(&self, query: DeleteAgentSessionQuery) -> Result<(), PortError> {
        let project_id =
            ProjectId::new(query.project_id).map_err(|e| PortError::Validation(e.to_string()))?;
        self.projects
            .find_by_id(&project_id)
            .await?
            .ok_or_else(|| PortError::Validation("project not found".to_owned()))?;
        let session_id = AgentSessionId::new(query.session_id)
            .map_err(|e| PortError::Validation(e.to_string()))?;
        self.sessions.delete(&project_id, &session_id).await
    }
}
