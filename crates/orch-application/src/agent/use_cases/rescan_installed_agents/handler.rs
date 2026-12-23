//! [`RescanInstalledAgentsHandler`].

use super::output::RescanInstalledAgentsOutput;
use super::query::RescanInstalledAgentsQuery;
use crate::agent::ports::InstalledAgentsStore;
use crate::shared::ports::PortError;

/// Forces agent re-detection.
pub struct RescanInstalledAgentsHandler<'a> {
    store: &'a dyn InstalledAgentsStore,
}

impl<'a> RescanInstalledAgentsHandler<'a> {
    /// Creates the handler.
    #[must_use]
    pub const fn new(store: &'a dyn InstalledAgentsStore) -> Self {
        Self { store }
    }

    /// Runs a fresh scan.
    pub async fn handle(
        &self,
        _query: RescanInstalledAgentsQuery,
    ) -> Result<RescanInstalledAgentsOutput, PortError> {
        let snapshot = self.store.rescan_installed().await?;
        Ok(RescanInstalledAgentsOutput { snapshot })
    }
}
