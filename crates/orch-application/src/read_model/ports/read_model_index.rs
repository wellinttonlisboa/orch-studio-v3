//! Outbound port for the derived SQLite workspace index.

use orch_domain::{ProjectId, ReadModelStatus, WorkspaceSearchHit};

use crate::shared::ports::PortError;

/// Indexes project sources of truth into a search index that can be built again.
#[async_trait::async_trait]
pub trait ReadModelIndex: Send + Sync {
    /// Returns schema version, counts, and last rebuild timestamp.
    async fn status(&self) -> Result<ReadModelStatus, PortError>;

    /// Rebuilds the full workspace index or one project slice.
    async fn rebuild(&self, project_id: Option<&ProjectId>) -> Result<(), PortError>;

    /// Full-text search across indexed entities.
    async fn search(
        &self,
        query: &str,
        project_id: Option<&ProjectId>,
        limit: u32,
    ) -> Result<Vec<WorkspaceSearchHit>, PortError>;
}
