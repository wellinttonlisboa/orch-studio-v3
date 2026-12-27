//! Runs that ended.

use async_trait::async_trait;
use domain::{AgentRunId, AgentRunRecord, CardId, ProjectId};

use crate::board::AgentRunSummary;
use crate::shared::ports::PortError;

/// Keeps the last runs of each card.
#[async_trait]
pub trait AgentRunHistory: Send + Sync {
    /// Adds a run, and forgets the oldest ones of its card.
    async fn save(&self, project_id: &ProjectId, record: &AgentRunRecord) -> Result<(), PortError>;

    /// One run with all that it did.
    async fn find(
        &self,
        project_id: &ProjectId,
        run_id: &AgentRunId,
    ) -> Result<Option<AgentRunRecord>, PortError>;

    /// Runs of a card, newest first.
    async fn list_for_card(
        &self,
        project_id: &ProjectId,
        card_id: &CardId,
    ) -> Result<Vec<AgentRunSummary>, PortError>;
}
