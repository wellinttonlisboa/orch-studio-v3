//! [`SecretMetadata`] — metadata only, never raw secret bytes.

use crate::AgentProfileSlug;

use super::secret_key::SecretKey;
use super::secret_scope::SecretScope;

/// Persisted vault metadata row (no secret value).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SecretMetadata {
    scope: SecretScope,
    key: SecretKey,
    label: String,
    description: Option<String>,
    allowed_agent_profile_slugs: Vec<AgentProfileSlug>,
    created_at_unix_ms: i64,
    updated_at_unix_ms: i64,
}

impl SecretMetadata {
    /// Creates metadata for a newly stored secret.
    #[must_use]
    pub fn new(
        scope: SecretScope,
        key: SecretKey,
        label: impl Into<String>,
        description: Option<String>,
        allowed_agent_profile_slugs: Vec<AgentProfileSlug>,
        now_unix_ms: i64,
    ) -> Self {
        Self {
            scope,
            key,
            label: label.into(),
            description,
            allowed_agent_profile_slugs,
            created_at_unix_ms: now_unix_ms,
            updated_at_unix_ms: now_unix_ms,
        }
    }

    /// Rehydrates from persistence.
    #[must_use]
    pub fn restore(
        scope: SecretScope,
        key: SecretKey,
        label: String,
        description: Option<String>,
        allowed_agent_profile_slugs: Vec<AgentProfileSlug>,
        created_at_unix_ms: i64,
        updated_at_unix_ms: i64,
    ) -> Self {
        Self {
            scope,
            key,
            label,
            description,
            allowed_agent_profile_slugs,
            created_at_unix_ms,
            updated_at_unix_ms,
        }
    }

    /// Updates mutable descriptive fields.
    pub fn update_details(
        &mut self,
        label: impl Into<String>,
        description: Option<String>,
        allowed_agent_profile_slugs: Vec<AgentProfileSlug>,
        now_unix_ms: i64,
    ) {
        self.label = label.into();
        self.description = description;
        self.allowed_agent_profile_slugs = allowed_agent_profile_slugs;
        self.updated_at_unix_ms = now_unix_ms;
    }

    /// Scope partition.
    #[must_use]
    pub fn scope(&self) -> &SecretScope {
        &self.scope
    }

    /// Secret key.
    #[must_use]
    pub fn key(&self) -> &SecretKey {
        &self.key
    }

    /// Human label.
    #[must_use]
    pub fn label(&self) -> &str {
        &self.label
    }

    /// Optional long description.
    #[must_use]
    pub fn description(&self) -> Option<&str> {
        self.description.as_deref()
    }

    /// Profiles allowed to resolve the secret value server-side.
    #[must_use]
    pub fn allowed_agent_profile_slugs(&self) -> &[AgentProfileSlug] {
        &self.allowed_agent_profile_slugs
    }

    /// Whether the given profile may resolve the secret.
    #[must_use]
    pub fn allows_profile(&self, slug: &AgentProfileSlug) -> bool {
        self.allowed_agent_profile_slugs.iter().any(|allowed| allowed == slug)
    }

    /// Created timestamp.
    #[must_use]
    pub const fn created_at_unix_ms(&self) -> i64 {
        self.created_at_unix_ms
    }

    /// Updated timestamp.
    #[must_use]
    pub const fn updated_at_unix_ms(&self) -> i64 {
        self.updated_at_unix_ms
    }
}
