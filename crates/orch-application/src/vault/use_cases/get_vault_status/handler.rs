//! [`GetVaultStatusHandler`].

use super::output::GetVaultStatusOutput;
use super::query::GetVaultStatusQuery;
use crate::vault::ports::SecretStorePort;

/// Returns which vault storage adapter is active.
pub struct GetVaultStatusHandler<'a> {
    store: &'a dyn SecretStorePort,
}

impl<'a> GetVaultStatusHandler<'a> {
    /// Creates the handler.
    pub const fn new(store: &'a dyn SecretStorePort) -> Self {
        Self { store }
    }

    /// Reads the active backend kind.
    #[must_use]
    pub fn handle(&self, _query: GetVaultStatusQuery) -> GetVaultStatusOutput {
        GetVaultStatusOutput { backend_kind: self.store.backend_kind() }
    }
}
