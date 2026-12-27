//! [`MemoryUses`].

use async_trait::async_trait;
use domain::{AgentRunOwner, MemoryId, MemoryUse, ProjectId};

use crate::shared::ports::PortError;

/// Where each memory was of use.
#[async_trait]
pub trait MemoryUses: Send + Sync {
    /// Counts a use of each one.
    async fn add(
        &self,
        project_id: &ProjectId,
        owner: &AgentRunOwner,
        memories: &[MemoryId],
        now_unix_ms: i64,
    ) -> Result<(), PortError>;

    /// The ones of a project, the latest first.
    async fn list(&self, project_id: &ProjectId) -> Result<Vec<MemoryUse>, PortError>;

    /// Forgets the ones of a memory.
    async fn forget(&self, project_id: &ProjectId, id: &MemoryId) -> Result<(), PortError>;
}
