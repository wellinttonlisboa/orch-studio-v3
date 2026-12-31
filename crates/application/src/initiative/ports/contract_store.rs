//! [`ContractStore`].

use async_trait::async_trait;
use domain::{InitiativeId, SharedContract};

use crate::shared::ports::PortError;

/// Files of a shared contract.
#[async_trait]
pub trait ContractStore: Send + Sync {
    /// Folder where the planning agent writes artifacts.
    async fn output_dir(&self, id: &InitiativeId) -> Result<String, PortError>;

    /// Reads artifacts the planner wrote.
    async fn read(&self, id: &InitiativeId) -> Result<Vec<SharedContract>, PortError>;

    /// Writes artifacts.
    async fn write(&self, id: &InitiativeId, contracts: &[SharedContract])
    -> Result<(), PortError>;
}
