//! Update memory use case.

use crate::knowledge::ports::MemoryRepository;
use crate::shared::ports::{Clock, PortError};
use orch_domain::{MemoryId, ProjectId};

/// Updates memory content and metadata.
pub struct UpdateMemoryQuery {
    /// Registered project id.
    pub project_id: String,
    /// Memory id slug.
    pub memory_id: String,
    /// Memory title.
    pub title: String,
    /// Memory body text.
    pub content: String,
    /// Memory tag labels.
    pub tags: Vec<String>,
    /// Memory source label.
    pub source: String,
    /// Memory kind token.
    pub kind: String,
}

/// Updates a memory.
pub struct UpdateMemoryHandler<'a> {
    repo: &'a dyn MemoryRepository,
    clock: &'a dyn Clock,
}
impl<'a> UpdateMemoryHandler<'a> {
    /// Creates the handler.
    pub const fn new(repo: &'a dyn MemoryRepository, clock: &'a dyn Clock) -> Self {
        Self { repo, clock }
    }
    /// Applies memory field changes.
    pub async fn handle(&self, query: UpdateMemoryQuery) -> Result<(), PortError> {
        let project_id =
            ProjectId::new(query.project_id).map_err(|e| PortError::Validation(e.to_string()))?;
        let id =
            MemoryId::new(query.memory_id).map_err(|e| PortError::Validation(e.to_string()))?;
        let mut item = self
            .repo
            .find_by_id(&project_id, &id)
            .await?
            .ok_or_else(|| PortError::Validation("memory not found".into()))?;
        let now = crate::shared::ports::domain_unix_ms(self.clock)?;
        item.update(query.title, query.content, query.tags, query.source, query.kind, now)
            .map_err(|e| PortError::Validation(e.to_string()))?;

        self.repo.save(&project_id, &item).await
    }
}
