//! Ends the copy of the project where a conversation works.

use domain::{AgentRunOwner, AgentSession};

use crate::agent_run::ports::AgentRunRegistry;
use crate::agent_session::ports::{
    AgentSessionRepository, MergeWorks, SessionCheckpointRepository, SessionCopies,
};
use crate::agent_session::session_with_copy::SessionWithCopy;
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
    works: &'a dyn MergeWorks,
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
        works: &'a dyn MergeWorks,
        runs: &'a dyn AgentRunRegistry,
    ) -> Self {
        Self { projects, sessions, checkpoints, copies, works, runs }
    }

    /// Refused while the agent works there.
    pub async fn handle(&self, query: CloseSessionCopyQuery) -> Result<AgentSession, PortError> {
        let own = SessionWithCopy::find(self.projects, self.sessions, query.session_id).await?;
        let SessionWithCopy { mut session, project, copy } = own;
        let owner = AgentRunOwner::Conversation(session.id().clone());
        if self.runs.active(session.project_id(), &owner).await?.is_some() {
            return Err(PortError::Refused { code: "session.busy", subject: String::new() });
        }
        if query.bring {
            let work = self.works.load(&project, &copy).await?;
            self.copies.bring(&project, &copy, &work).await?;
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
