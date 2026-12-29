//! What a conversation did in its copy of the project.

use crate::agent_session::ports::{
    AgentSessionRepository, MergeWorks, SessionCopies, SessionCopyChanges,
};
use crate::agent_session::session_with_copy::SessionWithCopy;
use crate::project::ports::ProjectRepository;
use crate::shared::ports::PortError;

/// What a copy has.
pub struct GetSessionCopyChangesOutput {
    /// What the conversation did in it.
    pub changes: SessionCopyChanges,
    /// Whether a person began to decide its conflicts.
    pub is_merging: bool,
}

/// Reads the changes of a copy.
pub struct GetSessionCopyChangesHandler<'a> {
    projects: &'a dyn ProjectRepository,
    sessions: &'a dyn AgentSessionRepository,
    copies: &'a dyn SessionCopies,
    works: &'a dyn MergeWorks,
}

impl<'a> GetSessionCopyChangesHandler<'a> {
    /// Creates the handler.
    #[must_use]
    pub const fn new(
        projects: &'a dyn ProjectRepository,
        sessions: &'a dyn AgentSessionRepository,
        copies: &'a dyn SessionCopies,
        works: &'a dyn MergeWorks,
    ) -> Self {
        Self { projects, sessions, copies, works }
    }

    /// Refused for a conversation that works in the project itself.
    pub async fn handle(
        &self,
        session_id: String,
    ) -> Result<GetSessionCopyChangesOutput, PortError> {
        let own = SessionWithCopy::find(self.projects, self.sessions, session_id).await?;
        let changes = self.copies.changes(&own.project, &own.copy).await?;
        let work = self.works.load(&own.project, &own.copy).await?;
        Ok(GetSessionCopyChangesOutput { changes, is_merging: !work.is_empty() })
    }
}
