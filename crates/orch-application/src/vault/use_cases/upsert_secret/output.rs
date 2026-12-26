//! [`UpsertSecretOutput`].

use orch_domain::SecretMetadata;

/// Saved vault metadata (value stays in the secret store).
pub struct UpsertSecretOutput {
    /// Persisted metadata row.
    pub metadata: SecretMetadata,
}
