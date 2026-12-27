use crate::git::ports::GitRepository;
use crate::project::ports::ProjectRepository;
use crate::shared::ports::PortError;
use orch_domain::ProjectId;

pub struct UnstageFilesQuery {
    pub project_id: String,
    pub paths: Vec<String>,
}

pub struct UnstageFilesHandler<'a> {
    projects: &'a dyn ProjectRepository,
    git: &'a dyn GitRepository,
}

impl<'a> UnstageFilesHandler<'a> {
    #[must_use]
    pub const fn new(projects: &'a dyn ProjectRepository, git: &'a dyn GitRepository) -> Self {
        Self { projects, git }
    }

    pub async fn handle(&self, query: UnstageFilesQuery) -> Result<(), PortError> {
        let id = ProjectId::new(query.project_id).map_err(PortError::rejected)?;
        let project = self
            .projects
            .find_by_id(&id)
            .await?
            .ok_or_else(|| PortError::missing("project.not_found", ""))?;
        self.git.unstage(project.path(), &query.paths).await
    }
}
