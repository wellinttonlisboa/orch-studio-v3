//! [`UpsertSecretQuery`].

use std::fmt;

use orch_domain::{AgentProfileSlug, SecretKey, SecretScope};

/// Stores secret bytes and metadata together.
pub struct UpsertSecretQuery {
    /// Vault partition.
    pub scope: SecretScope,
    /// Secret key.
    pub key: SecretKey,
    /// Human label.
    pub label: String,
    /// Optional description.
    pub description: Option<String>,
    /// Profiles allowed to resolve server-side.
    pub allowed_agent_profile_slugs: Vec<AgentProfileSlug>,
    /// Raw secret bytes when rotating; `None` keeps the existing stored value.
    pub value: Option<Vec<u8>>,
}

impl fmt::Debug for UpsertSecretQuery {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("UpsertSecretQuery")
            .field("scope", &self.scope)
            .field("key", &self.key)
            .field("label", &self.label)
            .field("description", &self.description)
            .field("allowed_agent_profile_slugs", &self.allowed_agent_profile_slugs)
            .field("value", &self.value.as_ref().map(|_| "[REDACTED]"))
            .finish()
    }
}
