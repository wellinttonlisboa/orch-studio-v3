use orch_domain::ProjectId;

use super::output::ListMemoriesOutput;
use super::query::ListMemoriesQuery;
use crate::knowledge::ports::MemoryRepository;
use crate::project::ports::ProjectRepository;
use crate::shared::ports::PortError;

pub struct ListMemoriesHandler<'a> {
    projects: &'a dyn ProjectRepository,
    repo: &'a dyn MemoryRepository,
}

impl<'a> ListMemoriesHandler<'a> {
    pub const fn new(projects: &'a dyn ProjectRepository, repo: &'a dyn MemoryRepository) -> Self {
        Self { projects, repo }
    }

    pub async fn handle(&self, query: ListMemoriesQuery) -> Result<ListMemoriesOutput, PortError> {
        let project_id =
            ProjectId::new(query.project_id).map_err(|e| PortError::Validation(e.to_string()))?;
        if self.projects.find_by_id(&project_id).await?.is_none() {
            return Err(PortError::Validation("project not found".into()));
        }
        let mut items = self.repo.list(&project_id).await?;
        if let Some(tag) = query.tag {
            items.retain(|m| m.has_tag(&tag));
        }
        Ok(ListMemoriesOutput { items })
    }
}
