//! Ends the copy of the project where a conversation works.

use domain::{AgentRunOwner, AgentSession, AgentSessionId};

use crate::agent_run::ports::AgentRunRegistry;
use crate::agent_session::ports::{
    AgentSessionRepository, SessionCheckpointRepository, SessionCopies,
};
use crate::agent_session::project_of_session::project_path_of;
use crate::project::ports::ProjectRepository;
use crate::shared::ports::PortError;

/// Which conversation, and what happens to what it did.
pub struct CloseSessionCopyQuery {
    /// Session id.
    pub session_id: String,
    /// Whether the changes go to the project; they are lost otherwise.
    pub bring: bool,
}

/// Brings or discards the work of a copy. The conversation goes on in the project itself.
pub struct CloseSessionCopyHandler<'a> {
    projects: &'a dyn ProjectRepository,
    sessions: &'a dyn AgentSessionRepository,
    checkpoints: &'a dyn SessionCheckpointRepository,
    copies: &'a dyn SessionCopies,
    runs: &'a dyn AgentRunRegistry,
}

impl<'a> CloseSessionCopyHandler<'a> {
    /// Creates the handler.
    #[must_use]
    pub const fn new(
        projects: &'a dyn ProjectRepository,
        sessions: &'a dyn AgentSessionRepository,
        checkpoints: &'a dyn SessionCheckpointRepository,
        copies: &'a dyn SessionCopies,
        runs: &'a dyn AgentRunRegistry,
    ) -> Self {
        Self { projects, sessions, checkpoints, copies, runs }
    }

    /// Refused while the agent works there.
    pub async fn handle(&self, query: CloseSessionCopyQuery) -> Result<AgentSession, PortError> {
        let id = AgentSessionId::new(query.session_id).map_err(PortError::rejected)?;
        let session = self.sessions.find_by_id(&id).await?;
        let mut session = session.ok_or_else(|| PortError::missing("session.not_found", ""))?;
        let owner = AgentRunOwner::Conversation(id.clone());
        if self.runs.active(session.project_id(), &owner).await?.is_some() {
            return Err(PortError::Refused { code: "session.busy", subject: String::new() });
        }
        let project = project_path_of(self.projects, &session).await?;
        let copy = session.copy().cloned();
        let copy = copy.ok_or_else(|| PortError::missing("session.copy_not_found", ""))?;
        if query.bring {
            self.copies.bring(&project, &copy).await?;
            // The changes are in the project now: they must not be brought twice, whatever happens
            // to the copy.
            self.leave(&mut session).await?;
            let _ = self.copies.discard(&project, &copy).await;
        } else {
            self.copies.discard(&project, &copy).await?;
            self.leave(&mut session).await?;
        }
        Ok(session)
    }

    /// Its checkpoints are of the copy: in the project they would undo the work of others.
    async fn leave(&self, session: &mut AgentSession) -> Result<(), PortError> {
        session.work_in(None);
        self.sessions.save(session).await?;
        self.checkpoints.forget(session.id()).await
    }
}
