//! [`ListAgentSessionsHandler`].

use crate::agent_session::ports::AgentSessionRepository;
use crate::project::ports::ProjectRepository;
use crate::shared::ports::PortError;
use orch_domain::{AgentSession, ProjectId};

/// Lists agent sessions for one project.
pub struct ListAgentSessionsQuery {
    /// Registered project id.
    pub project_id: String,
}

/// Sessions for a project.
pub struct ListAgentSessionsOutput {
    /// Newest-first sessions.
    pub sessions: Vec<AgentSession>,
}

/// Lists persisted agent sessions for a project.
pub struct ListAgentSessionsHandler<'a> {
    projects: &'a dyn ProjectRepository,
    sessions: &'a dyn AgentSessionRepository,
}

impl<'a> ListAgentSessionsHandler<'a> {
    /// Creates the handler.
    #[must_use]
    pub const fn new(
        projects: &'a dyn ProjectRepository,
        sessions: &'a dyn AgentSessionRepository,
    ) -> Self {
        Self { projects, sessions }
    }

    /// Lists sessions stored for the project.
    pub async fn handle(
        &self,
        query: ListAgentSessionsQuery,
    ) -> Result<ListAgentSessionsOutput, PortError> {
        let project_id =
            ProjectId::new(query.project_id).map_err(|e| PortError::Validation(e.to_string()))?;
        self.projects
            .find_by_id(&project_id)
            .await?
            .ok_or_else(|| PortError::Validation("project not found".to_owned()))?;
        let sessions = self.sessions.list(&project_id).await?;
        Ok(ListAgentSessionsOutput { sessions })
    }
}
