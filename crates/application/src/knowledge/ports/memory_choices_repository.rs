//! [`MemoryChoicesRepository`].

use async_trait::async_trait;
use domain::{MemoryChoices, ProjectId};

use crate::shared::ports::PortError;

/// What the person chose about the memory, on this computer.
#[async_trait]
pub trait MemoryChoicesRepository: Send + Sync {
    /// Choices of a project or, without one, the general ones.
    async fn load(&self, project_id: Option<&ProjectId>) -> Result<MemoryChoices, PortError>;

    /// Replaces them.
    async fn save(
        &self,
        project_id: Option<&ProjectId>,
        choices: MemoryChoices,
    ) -> Result<(), PortError>;
}
