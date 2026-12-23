//! [`RagRepository`] outbound port.

use async_trait::async_trait;
use orch_domain::{ProjectId, RagConfig, RagIndexStatus};

use crate::shared::ports::PortError;

/// Persists RAG configuration and reads index status snapshots.
#[async_trait]
pub trait RagRepository: Send + Sync {
    /// Loads config or defaults when unset.
    async fn get_config(&self, project_id: &ProjectId) -> Result<RagConfig, PortError>;

    /// Persists configuration for a project.
    async fn save_config(
        &self,
        project_id: &ProjectId,
        config: &RagConfig,
    ) -> Result<(), PortError>;

    /// Observes index metadata on disk.
    async fn get_status(&self, project_id: &ProjectId) -> Result<RagIndexStatus, PortError>;
}
