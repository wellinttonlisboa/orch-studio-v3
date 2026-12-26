//! [`UpsertSecretQuery`].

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
    /// Raw secret bytes.
    pub value: Vec<u8>,
}
