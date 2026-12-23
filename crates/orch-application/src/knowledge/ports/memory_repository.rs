//! [`MemoryRepository`] outbound port.

use async_trait::async_trait;
use orch_domain::{MemoryId, ProjectId, ProjectMemory};

use crate::shared::ports::PortError;

#[async_trait]
pub trait MemoryRepository: Send + Sync {
    async fn list(&self, project_id: &ProjectId) -> Result<Vec<ProjectMemory>, PortError>;
    async fn find_by_id(
        &self,
        project_id: &ProjectId,
        id: &MemoryId,
    ) -> Result<Option<ProjectMemory>, PortError>;
    async fn save(&self, project_id: &ProjectId, item: &ProjectMemory) -> Result<(), PortError>;
    async fn delete(&self, project_id: &ProjectId, id: &MemoryId) -> Result<(), PortError>;
}
