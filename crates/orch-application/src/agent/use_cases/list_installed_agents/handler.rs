//! [`ListInstalledAgentsHandler`].

use super::output::ListInstalledAgentsOutput;
use super::query::ListInstalledAgentsQuery;
use crate::agent::ports::InstalledAgentsStore;
use crate::shared::ports::PortError;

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
