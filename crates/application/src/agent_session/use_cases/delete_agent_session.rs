//! [`DeleteAgentSessionHandler`].

use crate::agent_run::ports::{AgentRunHistory, AgentRunRegistry};
use crate::agent_session::ports::{
    AgentSessionRepository, AttachmentStore, QueuedMessages, SessionCopies,
};
use crate::project::ports::ProjectRepository;
use crate::shared::ports::PortError;
use domain::{AgentRunOwner, AgentSession, AgentSessionId, ProjectId};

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
    copies: &'a dyn SessionCopies,
    queue: &'a dyn QueuedMessages,
    attachments: &'a dyn AttachmentStore,
}

impl<'a> DeleteAgentSessionHandler<'a> {
    /// Creates the handler.
    #[must_use]
    pub const fn new(
        projects: &'a dyn ProjectRepository,
        sessions: &'a dyn AgentSessionRepository,
        runs: &'a dyn AgentRunRegistry,
        history: &'a dyn AgentRunHistory,
        copies: &'a dyn SessionCopies,
        queue: &'a dyn QueuedMessages,
        attachments: &'a dyn AttachmentStore,
    ) -> Self {
        Self { projects, sessions, runs, history, copies, queue, attachments }
    }

    /// Deletes the session with its runs and its copy of the project, unless its agent is working.
    pub async fn handle(&self, query: DeleteAgentSessionQuery) -> Result<(), PortError> {
        let project_id = ProjectId::new(query.project_id).map_err(PortError::rejected)?;
        let project = self
            .projects
            .find_by_id(&project_id)
            .await?
            .ok_or_else(|| PortError::missing("project.not_found", ""))?;
        let session_id = AgentSessionId::new(query.session_id).map_err(PortError::rejected)?;
        let owner = AgentRunOwner::Conversation(session_id.clone());
        if self.runs.active(&project_id, &owner).await?.is_some() {
            return Err(PortError::Refused { code: "session.busy", subject: String::new() });
        }
        let session = self.sessions.get(&project_id, &session_id).await?;
        if let Some(copy) = session.as_ref().and_then(AgentSession::copy) {
            self.copies.discard(project.path(), copy).await?;
        }
        self.queue.forget(&session_id).await?;
        self.sessions.delete(&project_id, &session_id).await?;
        self.attachments.forget(&session_id).await?;
        self.history.forget(&project_id, &owner).await
    }
}
