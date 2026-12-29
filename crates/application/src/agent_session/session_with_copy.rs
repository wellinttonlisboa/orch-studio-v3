//! [`SessionWithCopy`].

use domain::{AgentSession, AgentSessionId, ProjectPath, SessionCopy};

use super::ports::AgentSessionRepository;
use super::project_of_session::project_path_of;
use crate::project::ports::ProjectRepository;
use crate::shared::ports::PortError;

/// A conversation that works in a copy.
pub(super) struct SessionWithCopy {
    pub(super) session: AgentSession,
    pub(super) project: ProjectPath,
    pub(super) copy: SessionCopy,
}

impl SessionWithCopy {
    /// Refused for a conversation that works in the project itself.
    pub(super) async fn find(
        projects: &dyn ProjectRepository,
        sessions: &dyn AgentSessionRepository,
        session_id: String,
    ) -> Result<Self, PortError> {
        let id = AgentSessionId::new(session_id).map_err(PortError::rejected)?;
        let session = sessions.find_by_id(&id).await?;
        let session = session.ok_or_else(|| PortError::missing("session.not_found", ""))?;
        let project = project_path_of(projects, &session).await?;
        let copy = session.copy().cloned();
        let copy = copy.ok_or_else(|| PortError::missing("session.copy_not_found", ""))?;
        Ok(Self { session, project, copy })
    }
}
