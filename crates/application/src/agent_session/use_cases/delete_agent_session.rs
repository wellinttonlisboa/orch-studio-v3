//! [`DeleteAgentSessionHandler`].

use crate::agent_run::ports::{AgentRunHistory, AgentRunRegistry};
use crate::agent_session::ports::AgentSessionRepository;
use crate::project::ports::ProjectRepository;
use crate::shared::ports::PortError;
use domain::{AgentRunOwner, AgentSessionId, ProjectId};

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
    runs: &'a dyn AgentRunRegistry,
    history: &'a dyn AgentRunHistory,
}

impl<'a> DeleteAgentSessionHandler<'a> {
    /// Creates the handler.
    #[must_use]
    pub const fn new(
        projects: &'a dyn ProjectRepository,
        sessions: &'a dyn AgentSessionRepository,
        runs: &'a dyn AgentRunRegistry,
        history: &'a dyn AgentRunHistory,
    ) -> Self {
        Self { projects, sessions, runs, history }
    }

    /// Deletes the session and its runs, unless its agent is working.
    pub async fn handle(&self, query: DeleteAgentSessionQuery) -> Result<(), PortError> {
        let project_id = ProjectId::new(query.project_id).map_err(PortError::rejected)?;
        self.projects
            .find_by_id(&project_id)
            .await?
            .ok_or_else(|| PortError::missing("project.not_found", ""))?;
        let session_id = AgentSessionId::new(query.session_id).map_err(PortError::rejected)?;
        let owner = AgentRunOwner::Conversation(session_id.clone());
        if self.runs.active(&project_id, &owner).await?.is_some() {
            return Err(PortError::Refused { code: "session.busy", subject: String::new() });
        }
        self.sessions.delete(&project_id, &session_id).await?;
        self.history.forget(&project_id, &owner).await
    }
}
