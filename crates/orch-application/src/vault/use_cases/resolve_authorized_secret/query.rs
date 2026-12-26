//! [`ResolveAuthorizedSecretQuery`].

use orch_domain::{AgentProfileSlug, SecretKey, SecretScope};

/// Server-side secret resolution for an authorized agent profile.
pub struct ResolveAuthorizedSecretQuery {
    /// Requesting profile slug.
    pub agent_profile_slug: AgentProfileSlug,
    /// Vault partition.
    pub scope: SecretScope,
    /// Secret key.
    pub key: SecretKey,
}
