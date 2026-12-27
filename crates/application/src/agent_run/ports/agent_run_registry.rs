//! Registry of live agent runs.

use async_trait::async_trait;
use domain::{AgentRunOwner, AgentRunSnapshot, ProjectId};

use crate::shared::ports::PortError;

/// Tracks active and recent agent runs.
#[async_trait]
pub trait AgentRunRegistry: Send + Sync {
    /// The run that is happening for a card or a conversation, if any.
    async fn active(
        &self,
        project_id: &ProjectId,
        owner: &AgentRunOwner,
    ) -> Result<Option<AgentRunSnapshot>, PortError>;

    /// Snapshot by run id.
    async fn get(
        &self,
        project_id: &ProjectId,
        run_id: &domain::AgentRunId,
    ) -> Result<Option<AgentRunSnapshot>, PortError>;

    /// Persists a new or updated snapshot.
    async fn upsert(
        &self,
        project_id: &ProjectId,
        snapshot: AgentRunSnapshot,
    ) -> Result<(), PortError>;
    /// Recent snapshots for attention aggregation.
    async fn list_for_project(
        &self,
        project_id: &ProjectId,
    ) -> Result<Vec<AgentRunSnapshot>, PortError>;
}
