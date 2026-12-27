//! [`MemoryRepository`] outbound port.

use async_trait::async_trait;
use domain::{Memory, MemoryId, ProjectId};

use crate::shared::ports::PortError;

/// Memories of the projects, of the team and of the person.
#[async_trait]
pub trait MemoryRepository: Send + Sync {
    /// The newest first. One that cannot be read does not hide the others.
    async fn list(&self, project_id: &ProjectId) -> Result<Vec<Memory>, PortError>;

    /// Keeps one where its owner has them, and nowhere else.
    async fn save(&self, project_id: &ProjectId, memory: &Memory) -> Result<(), PortError>;

    /// Forgets one. One that is gone is no error.
    async fn delete(&self, project_id: &ProjectId, id: &MemoryId) -> Result<(), PortError>;
}
