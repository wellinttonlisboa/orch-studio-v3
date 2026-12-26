//! Delete memory use case.

use crate::knowledge::ports::MemoryRepository;
use crate::shared::ports::PortError;
use orch_domain::{MemoryId, ProjectId};

/// Deletes a memory by id.
pub struct DeleteMemoryQuery {
    /// Registered project id.
    pub project_id: String,
    /// Memory id slug.
    pub memory_id: String,
}

/// Deletes a memory.
pub struct DeleteMemoryHandler<'a> {
    repo: &'a dyn MemoryRepository,
}
impl<'a> DeleteMemoryHandler<'a> {
    /// Creates the handler.
    pub const fn new(repo: &'a dyn MemoryRepository) -> Self {
        Self { repo }
    }
    /// Removes the memory from the repository.
    pub async fn handle(&self, query: DeleteMemoryQuery) -> Result<(), PortError> {
        let project_id =
            ProjectId::new(query.project_id).map_err(|e| PortError::Validation(e.to_string()))?;
        let id =
            MemoryId::new(query.memory_id).map_err(|e| PortError::Validation(e.to_string()))?;
        self.repo.delete(&project_id, &id).await
    }
}
