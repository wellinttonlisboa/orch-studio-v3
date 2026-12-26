//! Get vault status use case.

use crate::vault::ports::SecretStorePort;
use orch_domain::VaultBackendKind;

/// Reports active vault backend kind.
pub struct GetVaultStatusQuery;

/// Active secret store backend.
pub struct GetVaultStatusOutput {
    /// Backend kind for UI badge.
    pub backend_kind: VaultBackendKind,
}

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
