//! [`RagIndexPort`] outbound port.

use async_trait::async_trait;
use orch_domain::{ProjectId, RagSearchHit};

use crate::shared::ports::PortError;

/// Rebuilds and queries the SQLite FTS index.
#[async_trait]
pub trait RagIndexPort: Send + Sync {
    /// Reindexes knowledge and project files for a project.
    async fn reindex_project(&self, project_id: &ProjectId) -> Result<(), PortError>;

    /// Runs a full-text search when RAG is enabled.
    async fn search_project(
        &self,
        project_id: &ProjectId,
        query: &str,
        limit: u32,
    ) -> Result<Vec<RagSearchHit>, PortError>;
}
