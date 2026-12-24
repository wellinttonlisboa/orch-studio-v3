//! Registry of live agent runs per card.

use async_trait::async_trait;
use orch_domain::{AgentRunSnapshot, CardId, ProjectId};

use crate::shared::ports::PortError;

/// Tracks active and recent agent runs.
#[async_trait]
pub trait AgentRunRegistry: Send + Sync {
    /// Active run for a card, if any.
    async fn active_for_card(
        &self,
        project_id: &ProjectId,
        card_id: &CardId,
    ) -> Result<Option<AgentRunSnapshot>, PortError>;

    /// Snapshot by run id.
    async fn get(
        &self,
        project_id: &ProjectId,
        run_id: &orch_domain::AgentRunId,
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
