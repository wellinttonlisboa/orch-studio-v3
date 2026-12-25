//! [`ProjectAgentOverrideStore`] outbound port.

use async_trait::async_trait;
use orch_domain::{AgentProfileSlug, ProjectAgentOverride, ProjectId};

use crate::shared::ports::PortError;

/// Reads and writes `.orch-v3/agents/<slug>.toml` overrides.
#[async_trait]
pub trait ProjectAgentOverrideStore: Send + Sync {
    /// Lists slugs that have override files in the project.
    async fn list_override_slugs(
        &self,
        project_id: &ProjectId,
    ) -> Result<Vec<AgentProfileSlug>, PortError>;

    /// Loads an override when the file exists.
    async fn load_override(
        &self,
        project_id: &ProjectId,
        slug: &AgentProfileSlug,
    ) -> Result<Option<ProjectAgentOverride>, PortError>;

    /// Writes or replaces an override file.
    async fn save_override(
        &self,
        project_id: &ProjectId,
        override_doc: &ProjectAgentOverride,
    ) -> Result<(), PortError>;

    /// Removes the override file when present.
    async fn clear_override(
        &self,
        project_id: &ProjectId,
        slug: &AgentProfileSlug,
    ) -> Result<(), PortError>;
}
