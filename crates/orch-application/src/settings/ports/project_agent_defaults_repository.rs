//! Outbound port for per-project agent CLI defaults.

use async_trait::async_trait;
use orch_domain::{ProjectAgentDefaults, ProjectId};

use crate::shared::ports::PortError;

/// Persists `.orch-v3/settings.json` agent defaults for a project workspace.
#[async_trait]
pub trait ProjectAgentDefaultsRepository: Send + Sync {
    /// Loads project defaults or empty when missing.
    async fn load(&self, project_id: &ProjectId) -> Result<ProjectAgentDefaults, PortError>;

    /// Persists project defaults.
    async fn save(
        &self,
        project_id: &ProjectId,
        defaults: &ProjectAgentDefaults,
    ) -> Result<(), PortError>;
}
