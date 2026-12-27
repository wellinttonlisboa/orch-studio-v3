//! [`DeleteMemoryHandler`].

use domain::{MemoryId, ProjectId};

use crate::knowledge::ports::{MemoryRepository, MemoryUses};
use crate::shared::ports::PortError;

/// Forgets a memory, and where it was used.
pub struct DeleteMemoryHandler<'a> {
    memories: &'a dyn MemoryRepository,
    uses: &'a dyn MemoryUses,
}

impl<'a> DeleteMemoryHandler<'a> {
    /// Creates the handler.
    #[must_use]
    pub const fn new(memories: &'a dyn MemoryRepository, uses: &'a dyn MemoryUses) -> Self {
        Self { memories, uses }
    }

    /// Runs the use case.
    pub async fn handle(&self, project_id: String, id: String) -> Result<(), PortError> {
        let project_id = ProjectId::new(project_id).map_err(PortError::rejected)?;
        let id = MemoryId::new(id).map_err(PortError::rejected)?;
        self.memories.delete(&project_id, &id).await?;
        self.uses.forget(&project_id, &id).await
    }
}
