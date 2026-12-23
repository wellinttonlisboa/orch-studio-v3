//! [`CreateMemoryHandler`].

use super::output::CreateMemoryOutput;
use super::query::CreateMemoryQuery;
use crate::knowledge::ports::MemoryRepository;
use crate::project::ports::ProjectRepository;
use crate::shared::ports::{Clock, PortError};
use orch_domain::{MemoryId, ProjectId, ProjectMemory};

/// Creates a project memory.
pub struct CreateMemoryHandler<'a> {
    projects: &'a dyn ProjectRepository,
    repo: &'a dyn MemoryRepository,
    clock: &'a dyn Clock,
}
impl<'a> CreateMemoryHandler<'a> {
    /// Creates the handler.
    pub const fn new(
        projects: &'a dyn ProjectRepository,
        repo: &'a dyn MemoryRepository,
        clock: &'a dyn Clock,
    ) -> Self {
        Self { projects, repo, clock }
    }
    /// Persists a new memory entry.
    pub async fn handle(&self, query: CreateMemoryQuery) -> Result<CreateMemoryOutput, PortError> {
        let project_id =
            ProjectId::new(query.project_id).map_err(|e| PortError::Validation(e.to_string()))?;
        if self.projects.find_by_id(&project_id).await?.is_none() {
            return Err(PortError::Validation("project not found".into()));
        }
        let now = crate::shared::ports::domain_unix_ms(self.clock)?;
        let id = MemoryId::new(format!("memory-{now}"))
            .map_err(|e| PortError::Validation(e.to_string()))?;
        let item = ProjectMemory::new(
            id,
            query.title,
            query.content,
            query.tags,
            query.source,
            query.kind,
            now,
        )
        .map_err(|e| PortError::Validation(e.to_string()))?;
        self.repo.save(&project_id, &item).await?;
        Ok(CreateMemoryOutput { item })
    }
}
