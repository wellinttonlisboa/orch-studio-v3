//! [`ListAgentSessionsHandler`].

use crate::agent_run::ports::AgentRunRegistry;
use crate::agent_session::AgentSessionStanding;
use crate::agent_session::ports::{AgentSessionRepository, QueuedMessages};
use crate::project::ports::ProjectRepository;
use crate::shared::ports::PortError;
use domain::ProjectId;

/// Lists agent sessions for one project.
pub struct ListAgentSessionsQuery {
    /// Registered project id.
    pub project_id: String,
}

/// Sessions for a project.
pub struct ListAgentSessionsOutput {
    /// Newest-first sessions.
    pub sessions: Vec<AgentSessionStanding>,
}

/// Lists persisted agent sessions for a project.
pub struct ListAgentSessionsHandler<'a> {
    projects: &'a dyn ProjectRepository,
    sessions: &'a dyn AgentSessionRepository,
    runs: &'a dyn AgentRunRegistry,
    queue: &'a dyn QueuedMessages,
}

impl<'a> ListAgentSessionsHandler<'a> {
    /// Creates the handler.
    #[must_use]
    pub const fn new(
        projects: &'a dyn ProjectRepository,
        sessions: &'a dyn AgentSessionRepository,
        runs: &'a dyn AgentRunRegistry,
        queue: &'a dyn QueuedMessages,
    ) -> Self {
        Self { projects, sessions, runs, queue }
    }

    /// Lists sessions stored for the project.
    pub async fn handle(
        &self,
        query: ListAgentSessionsQuery,
    ) -> Result<ListAgentSessionsOutput, PortError> {
        let project_id = ProjectId::new(query.project_id).map_err(PortError::rejected)?;
        self.projects
            .find_by_id(&project_id)
            .await?
            .ok_or_else(|| PortError::missing("project.not_found", ""))?;
        let queued = self.queue.of_project(&project_id).await?;
        let runs = self.runs.list_for_project(&project_id).await?;
        let sessions = self.sessions.list(&project_id).await?;
        let standing = |session: domain::AgentSession| {
            let own = queued.iter().filter(|message| message.session_id() == session.id());
            let queue = own.cloned().collect();
            AgentSessionStanding::among(session, &runs).with_queue(queue)
        };
        let sessions = sessions.into_iter().map(standing).collect();
        Ok(ListAgentSessionsOutput { sessions })
    }
}
