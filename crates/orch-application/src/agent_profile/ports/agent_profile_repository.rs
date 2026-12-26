//! [`AgentProfileRepository`] outbound port.

use async_trait::async_trait;
use orch_domain::{AgentProfile, AgentProfileId, AgentProfileSlug};

use crate::shared::ports::PortError;

/// Persists global agent profiles in SQLite.
#[async_trait]
pub trait AgentProfileRepository: Send + Sync {
    /// Lists all global profiles (unordered).
    async fn list(&self) -> Result<Vec<AgentProfile>, PortError>;

    /// Finds a profile by slug.
    async fn find_by_slug(
        &self,
        slug: &AgentProfileSlug,
    ) -> Result<Option<AgentProfile>, PortError>;

    /// Finds a profile by id.
    async fn find_by_id(&self, id: &AgentProfileId) -> Result<Option<AgentProfile>, PortError>;

    /// Inserts or updates a profile.
    async fn save(&self, profile: &AgentProfile) -> Result<(), PortError>;

    /// Deletes a custom profile by slug (builtins refused).
    async fn delete(&self, slug: &AgentProfileSlug) -> Result<(), PortError>;
}
