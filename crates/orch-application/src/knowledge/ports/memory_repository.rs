//! [`MemoryRepository`] outbound port.

use async_trait::async_trait;
use orch_domain::{MemoryId, ProjectId, ProjectMemory};

use crate::shared::ports::PortError;

/// Persists durable project memories and notes.
#[async_trait]
pub trait MemoryRepository: Send + Sync {
    /// Lists memories for a project.
    async fn list(&self, project_id: &ProjectId) -> Result<Vec<ProjectMemory>, PortError>;

    /// Finds one memory by id.
    async fn find_by_id(
        &self,
        project_id: &ProjectId,
        id: &MemoryId,
    ) -> Result<Option<ProjectMemory>, PortError>;

    /// Inserts or updates a memory.
    async fn save(&self, project_id: &ProjectId, item: &ProjectMemory) -> Result<(), PortError>;

    /// Deletes a memory when present.
    async fn delete(&self, project_id: &ProjectId, id: &MemoryId) -> Result<(), PortError>;
}
