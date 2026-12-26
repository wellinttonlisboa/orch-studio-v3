//! [`StageHookExecutionRepository`] outbound port.

use async_trait::async_trait;
use orch_domain::{CardId, ProjectId, StageHookExecution};

use crate::shared::ports::PortError;

/// Persisted stage hook execution rows.
#[async_trait]
pub trait StageHookExecutionRepository: Send + Sync {
    /// Records one execution result.
    async fn record(
        &self,
        project_id: &ProjectId,
        execution: &StageHookExecution,
    ) -> Result<(), PortError>;

    /// Recent executions for a card, newest first.
    async fn list_for_card(
        &self,
        project_id: &ProjectId,
        card_id: &CardId,
        limit: u32,
    ) -> Result<Vec<StageHookExecution>, PortError>;
}
