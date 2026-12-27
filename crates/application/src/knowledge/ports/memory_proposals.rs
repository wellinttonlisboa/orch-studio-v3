//! [`MemoryProposals`].

use async_trait::async_trait;
use domain::{MemoryId, MemoryProposal, ProjectId};

use crate::shared::ports::PortError;

/// What agents learned and waits for a person, on this computer.
#[async_trait]
pub trait MemoryProposals: Send + Sync {
    /// The newest first.
    async fn list(&self, project_id: &ProjectId) -> Result<Vec<MemoryProposal>, PortError>;

    /// Adds or changes one.
    async fn save(
        &self,
        project_id: &ProjectId,
        proposal: &MemoryProposal,
    ) -> Result<(), PortError>;

    /// Lets go of one. One that is gone is no error.
    async fn delete(&self, project_id: &ProjectId, id: &MemoryId) -> Result<(), PortError>;
}
