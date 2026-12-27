use crate::git::ports::GitRepository;
use crate::project::ports::ProjectRepository;
use crate::shared::ports::PortError;
use orch_domain::ProjectId;

pub struct StageFilesQuery {
    pub project_id: String,
    pub paths: Vec<String>,
}

pub struct StageFilesHandler<'a> {
    projects: &'a dyn ProjectRepository,
    git: &'a dyn GitRepository,
}

impl<'a> StageFilesHandler<'a> {
    #[must_use]
    pub const fn new(projects: &'a dyn ProjectRepository, git: &'a dyn GitRepository) -> Self {
        Self { projects, git }
    }

    pub async fn handle(&self, query: StageFilesQuery) -> Result<(), PortError> {
        let id = ProjectId::new(query.project_id).map_err(PortError::rejected)?;
        let project = self
            .projects
            .find_by_id(&id)
            .await?
            .ok_or_else(|| PortError::missing("project.not_found", ""))?;
        self.git.stage(project.path(), &query.paths).await
    }
}
