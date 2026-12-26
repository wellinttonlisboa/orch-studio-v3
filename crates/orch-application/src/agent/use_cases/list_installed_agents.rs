//! List installed agents use case.

use crate::agent::ports::InstalledAgentsStore;
use crate::shared::ports::PortError;
use orch_domain::InstalledAgentsSnapshot;

/// Requests the cached installed-agents snapshot.
#[derive(Debug, Clone, Copy, Default)]

pub struct ListInstalledAgentsQuery;

/// Cached detection snapshot.
#[derive(Debug, Clone, PartialEq, Eq)]

/// Result payload.
pub struct ListInstalledAgentsOutput {
    /// Latest snapshot.
    pub snapshot: InstalledAgentsSnapshot,
}

/// Returns the cached installed-agents snapshot.
pub struct ListInstalledAgentsHandler<'a> {
    store: &'a dyn InstalledAgentsStore,
}

impl<'a> ListInstalledAgentsHandler<'a> {
    /// Creates the handler.
    #[must_use]
    pub const fn new(store: &'a dyn InstalledAgentsStore) -> Self {
        Self { store }
    }

    /// Loads or initializes the snapshot.
    pub async fn handle(
        &self,
        _query: ListInstalledAgentsQuery,
    ) -> Result<ListInstalledAgentsOutput, PortError> {
        let snapshot = self.store.list_installed().await?;
        Ok(ListInstalledAgentsOutput { snapshot })
    }
}
