//! Raw secret byte storage (OS keychain or encrypted fallback).

use orch_domain::SecretRef;

use crate::shared::ports::PortError;

/// Stores secret **values** outside SQLite and HTTP DTOs.
#[async_trait::async_trait]
pub trait SecretStorePort: Send + Sync {
    /// Persists or replaces secret bytes for a reference.
    async fn put(&self, reference: &SecretRef, value: &[u8]) -> Result<(), PortError>;

    /// Loads secret bytes (server-side only — never HTTP).
    async fn get(&self, reference: &SecretRef) -> Result<Option<Vec<u8>>, PortError>;

    /// Removes secret bytes.
    async fn delete(&self, reference: &SecretRef) -> Result<(), PortError>;

    /// Reports which backend implementation is active.
    fn backend_kind(&self) -> orch_domain::VaultBackendKind;
}
