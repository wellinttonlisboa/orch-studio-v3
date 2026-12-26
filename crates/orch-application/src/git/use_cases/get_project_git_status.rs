use crate::git::ports::GitRepository;
use crate::project::ports::ProjectRepository;
use crate::shared::ports::PortError;
use orch_domain::{GitStatus, ProjectId};

pub struct GetProjectGitStatusQuery {
    pub project_id: String,
}

/// Result payload.
pub struct GetProjectGitStatusOutput {
    pub status: GitStatus,
}

pub struct GetProjectGitStatusHandler<'a> {
    projects: &'a dyn ProjectRepository,
    git: &'a dyn GitRepository,
}

impl<'a> GetProjectGitStatusHandler<'a> {
    #[must_use]
    pub const fn new(projects: &'a dyn ProjectRepository, git: &'a dyn GitRepository) -> Self {
        Self { projects, git }
    }

    pub async fn handle(
        &self,
        query: GetProjectGitStatusQuery,
    ) -> Result<GetProjectGitStatusOutput, PortError> {
        let id =
            ProjectId::new(query.project_id).map_err(|e| PortError::Validation(e.to_string()))?;
        let project = self
            .projects
            .find_by_id(&id)
            .await?
            .ok_or_else(|| PortError::Validation("project not found".to_owned()))?;
        let status = self.git.status(project.path()).await?;
        Ok(GetProjectGitStatusOutput { status })
    }
}
