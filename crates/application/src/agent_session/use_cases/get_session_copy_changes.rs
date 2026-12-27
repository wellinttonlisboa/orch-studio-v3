//! What a conversation did in its copy of the project.

use domain::AgentSessionId;

use crate::agent_session::ports::{AgentSessionRepository, SessionCopies, SessionCopyChanges};
use crate::agent_session::project_of_session::project_path_of;
use crate::project::ports::ProjectRepository;
use crate::shared::ports::PortError;

/// Reads the changes of a copy.
pub struct GetSessionCopyChangesHandler<'a> {
    projects: &'a dyn ProjectRepository,
    sessions: &'a dyn AgentSessionRepository,
    copies: &'a dyn SessionCopies,
}

impl<'a> GetSessionCopyChangesHandler<'a> {
    /// Creates the handler.
    #[must_use]
    pub const fn new(
        projects: &'a dyn ProjectRepository,
        sessions: &'a dyn AgentSessionRepository,
        copies: &'a dyn SessionCopies,
    ) -> Self {
        Self { projects, sessions, copies }
    }

    /// Refused for a conversation that works in the project itself.
    pub async fn handle(&self, session_id: String) -> Result<SessionCopyChanges, PortError> {
        let id = AgentSessionId::new(session_id).map_err(PortError::rejected)?;
        let session = self.sessions.find_by_id(&id).await?;
        let session = session.ok_or_else(|| PortError::missing("session.not_found", ""))?;
        let project = project_path_of(self.projects, &session).await?;
        let copy =
            session.copy().ok_or_else(|| PortError::missing("session.copy_not_found", ""))?;
        self.copies.changes(&project, copy).await
    }
}
