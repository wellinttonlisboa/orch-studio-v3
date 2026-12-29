//! [`GetCopyMergeHandler`].

use domain::MergeWork;

use crate::agent_session::ports::{AgentSessionRepository, CopyMerge, MergeWorks, SessionCopies};
use crate::agent_session::session_with_copy::SessionWithCopy;
use crate::project::ports::ProjectRepository;
use crate::shared::ports::PortError;

/// How a copy comes together with its project, and what was decided about it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GetCopyMergeOutput {
    /// What comes by itself, and what does not.
    pub merge: CopyMerge,
    /// What was decided until now.
    pub work: MergeWork,
}

/// Tries to bring a copy to its project, and changes nothing.
pub struct GetCopyMergeHandler<'a> {
    /// Where the copies come from.
    pub projects: &'a dyn ProjectRepository,
    /// The conversations.
    pub sessions: &'a dyn AgentSessionRepository,
    /// The copies.
    pub copies: &'a dyn SessionCopies,
    /// What was decided.
    pub works: &'a dyn MergeWorks,
}

impl GetCopyMergeHandler<'_> {
    /// Runs the use case.
    pub async fn handle(&self, session_id: String) -> Result<GetCopyMergeOutput, PortError> {
        let own = SessionWithCopy::find(self.projects, self.sessions, session_id).await?;
        let merge = self.copies.merge(&own.project, &own.copy).await?;
        let work = self.works.load(&own.project, &own.copy).await?;
        Ok(GetCopyMergeOutput { merge, work })
    }
}
