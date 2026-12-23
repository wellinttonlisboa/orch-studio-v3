//! [`DetectInstalledAgentsHandler`].

use super::output::DetectInstalledAgentsOutput;
use super::query::DetectInstalledAgentsQuery;
use crate::agent::ports::InstalledAgentsStore;
use crate::shared::ports::PortError;

/// Returns the cached installed-agents snapshot (legacy alias).
pub struct DetectInstalledAgentsHandler<'a> {
    store: &'a dyn InstalledAgentsStore,
}

impl<'a> DetectInstalledAgentsHandler<'a> {
    /// Creates the handler.
    #[must_use]
    pub const fn new(store: &'a dyn InstalledAgentsStore) -> Self {
        Self { store }
    }

    /// Loads the latest snapshot.
    pub async fn handle(
        &self,
        _query: DetectInstalledAgentsQuery,
    ) -> Result<DetectInstalledAgentsOutput, PortError> {
        let snapshot = self.store.list_installed().await?;
        Ok(DetectInstalledAgentsOutput {
            detected_at: snapshot.detected_at().to_owned(),
            agents: snapshot.agents().to_vec(),
        })
    }
}
