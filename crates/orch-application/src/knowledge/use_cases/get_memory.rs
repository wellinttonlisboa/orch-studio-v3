//! Get memory use case.

use crate::knowledge::ports::MemoryRepository;
use crate::shared::ports::PortError;
use orch_domain::{MemoryId, ProjectId, ProjectMemory};

/// Loads a memory by id.
pub struct GetMemoryQuery {
    /// Registered project id.
    pub project_id: String,
    /// Memory id slug.
    pub memory_id: String,
}

/// Loaded memory.
/// Result payload.
pub struct GetMemoryOutput {
    /// Requested memory.
    pub item: ProjectMemory,
}

/// Loads one memory.
pub struct GetMemoryHandler<'a> {
    repo: &'a dyn MemoryRepository,
}
impl<'a> GetMemoryHandler<'a> {
    /// Creates the handler.
    pub const fn new(repo: &'a dyn MemoryRepository) -> Self {
        Self { repo }
    }
    /// Returns the memory aggregate by id.
    pub async fn handle(&self, query: GetMemoryQuery) -> Result<GetMemoryOutput, PortError> {
        let project_id =
            ProjectId::new(query.project_id).map_err(|e| PortError::Validation(e.to_string()))?;
        let id =
            MemoryId::new(query.memory_id).map_err(|e| PortError::Validation(e.to_string()))?;
        let item = self
            .repo
            .find_by_id(&project_id, &id)
            .await?
            .ok_or_else(|| PortError::Validation("memory not found".into()))?;
        Ok(GetMemoryOutput { item })
    }
}
