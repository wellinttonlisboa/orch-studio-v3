use super::output::ListAdrsOutput;
use super::query::ListAdrsQuery;
use crate::knowledge::ports::AdrRepository;
use crate::project::ports::ProjectRepository;
use crate::shared::ports::PortError;
use orch_domain::ProjectId;

pub struct ListAdrsHandler<'a> {
    projects: &'a dyn ProjectRepository,
    repo: &'a dyn AdrRepository,
}

impl<'a> ListAdrsHandler<'a> {
    pub const fn new(projects: &'a dyn ProjectRepository, repo: &'a dyn AdrRepository) -> Self {
        Self { projects, repo }
    }
    pub async fn handle(&self, query: ListAdrsQuery) -> Result<ListAdrsOutput, PortError> {
        let project_id =
            ProjectId::new(query.project_id).map_err(|e| PortError::Validation(e.to_string()))?;
        if self.projects.find_by_id(&project_id).await?.is_none() {
            return Err(PortError::Validation("project not found".into()));
        }
        let items = self.repo.list(&project_id).await?;

        Ok(ListAdrsOutput { items })
    }
}
