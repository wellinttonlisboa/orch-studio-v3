use crate::git::ports::GitRepository;
use crate::project::ports::ProjectRepository;
use crate::shared::ports::PortError;
use orch_domain::{CommitMessage, ProjectId};

pub struct CommitChangesQuery {
    pub project_id: String,
    pub message: String,
}

pub struct CommitChangesHandler<'a> {
    projects: &'a dyn ProjectRepository,
    git: &'a dyn GitRepository,
}

impl<'a> CommitChangesHandler<'a> {
    #[must_use]
    pub const fn new(projects: &'a dyn ProjectRepository, git: &'a dyn GitRepository) -> Self {
        Self { projects, git }
    }

    pub async fn handle(&self, query: CommitChangesQuery) -> Result<(), PortError> {
        let message =
            CommitMessage::new(query.message).map_err(|e| PortError::Validation(e.to_string()))?;
        let id =
            ProjectId::new(query.project_id).map_err(|e| PortError::Validation(e.to_string()))?;
        let project = self
            .projects
            .find_by_id(&id)
            .await?
            .ok_or_else(|| PortError::Validation("project not found".to_owned()))?;
        self.git.commit(project.path(), &message).await
    }
}
