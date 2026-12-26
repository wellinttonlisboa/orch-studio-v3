//! [`ListSecretMetadataOutput`].

use orch_domain::SecretMetadata;

/// Metadata rows for a vault scope.
pub struct ListSecretMetadataOutput {
    /// Metadata entries sorted by key.
    pub items: Vec<SecretMetadata>,
}
