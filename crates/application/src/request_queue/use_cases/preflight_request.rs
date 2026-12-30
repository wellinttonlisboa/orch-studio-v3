//! [`PreflightRequestHandler`].

use domain::{ProjectId, RequestWorkType};

use crate::agent_session::ports::SessionCopies;
use crate::project::ports::ProjectRepository;
use crate::shared::ports::PortError;

/// What a person is about to send.
pub struct PreflightRequestQuery {
    /// Project it is for.
    pub project_id: String,
    /// `card`, `chat` or `quick_task`.
    pub work_type: String,
}

/// Whether the work can start, and why it cannot.
pub struct PreflightRequestOutput {
    /// Whether the work can start.
    pub ready: bool,
    /// Why it cannot, when it cannot.
    pub code: Option<String>,
}

/// Checks a request before anything is created.
pub struct PreflightRequestHandler<'a> {
    projects: &'a dyn ProjectRepository,
    copies: &'a dyn SessionCopies,
}

impl<'a> PreflightRequestHandler<'a> {
    /// Creates the handler.
    #[must_use]
    pub const fn new(projects: &'a dyn ProjectRepository, copies: &'a dyn SessionCopies) -> Self {
        Self { projects, copies }
    }

    /// Chat needs a commit. Card and Quick task do not.
    pub async fn handle(
        &self,
        query: PreflightRequestQuery,
    ) -> Result<PreflightRequestOutput, PortError> {
        let project_id = ProjectId::new(query.project_id).map_err(PortError::rejected)?;
        let project = self
            .projects
            .find_by_id(&project_id)
            .await?
            .ok_or_else(|| PortError::missing("project.not_found", ""))?;
        let work_type = RequestWorkType::parse(&query.work_type).map_err(PortError::rejected)?;
        if work_type == RequestWorkType::Chat && !self.copies.has_commit(project.path()).await? {
            return Ok(PreflightRequestOutput {
                ready: false,
                code: Some("session.copy_needs_commit".to_owned()),
            });
        }
        Ok(PreflightRequestOutput { ready: true, code: None })
    }
}
