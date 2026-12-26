//! Rescan installed agents use case.

use crate::agent::ports::InstalledAgentsStore;
use crate::shared::ports::PortError;
use orch_domain::InstalledAgentsSnapshot;

/// Forces a fresh agent detection scan.
#[derive(Debug, Clone, Copy, Default)]

pub struct RescanInstalledAgentsQuery;

/// Post-rescan snapshot.
#[derive(Debug, Clone, PartialEq, Eq)]

/// Result payload.
pub struct RescanInstalledAgentsOutput {
    /// Updated snapshot.
    pub snapshot: InstalledAgentsSnapshot,
}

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

#[cfg(test)]
#[path = "rescan_installed_agents_test.rs"]
mod handler_test;
