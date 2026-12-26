//! [`ListSecretMetadataQuery`].

use orch_domain::SecretScope;

/// Lists vault metadata for a scope (no secret values).
pub struct ListSecretMetadataQuery {
    /// Global or project partition.
    pub scope: SecretScope,
}
