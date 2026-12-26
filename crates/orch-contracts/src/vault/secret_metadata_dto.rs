//! Vault metadata wire type (no secret values).

use orch_domain::SecretMetadata;
use serde::{Deserialize, Serialize};
use specta::Type;

/// Vault metadata row.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct SecretMetadataDto {
    /// `global` or `project:<id>` scope token.
    pub scope_token: String,
    /// Secret key.
    pub key: String,
    /// Human label.
    pub label: String,
    /// Optional description.
    pub description: Option<String>,
    /// Profiles allowed to resolve server-side.
    pub allowed_agent_profile_slugs: Vec<String>,
    /// Canonical secret reference (no bytes).
    pub reference: String,
    /// Created timestamp.
    #[specta(type = f64)]
    pub created_at_unix_ms: i64,
    /// Updated timestamp.
    #[specta(type = f64)]
    pub updated_at_unix_ms: i64,
}

impl From<SecretMetadata> for SecretMetadataDto {
    fn from(value: SecretMetadata) -> Self {
        let reference =
            orch_domain::SecretRef::new(value.scope().clone(), value.key().clone()).canonical();
        Self {
            scope_token: value.scope().route_scope_token(),
            key: value.key().as_str().to_owned(),
            label: value.label().to_owned(),
            description: value.description().map(str::to_owned),
            allowed_agent_profile_slugs: value
                .allowed_agent_profile_slugs()
                .iter()
                .map(|slug| slug.as_str().to_owned())
                .collect(),
            reference,
            created_at_unix_ms: value.created_at_unix_ms(),
            updated_at_unix_ms: value.updated_at_unix_ms(),
        }
    }
}
