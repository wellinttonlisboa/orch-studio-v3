//! [`DeleteSecretQuery`].

use orch_domain::{SecretKey, SecretScope};

/// Deletes a vault secret and its metadata.
pub struct DeleteSecretQuery {
    /// Vault partition.
    pub scope: SecretScope,
    /// Secret key.
    pub key: SecretKey,
}
