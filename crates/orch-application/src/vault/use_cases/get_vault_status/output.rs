//! [`GetVaultStatusOutput`].

use orch_domain::VaultBackendKind;

/// Active secret store backend.
pub struct GetVaultStatusOutput {
    /// Backend kind for UI badge.
    pub backend_kind: VaultBackendKind,
}
