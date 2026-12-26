//! Get validated agent run snapshot.

use crate::board::ports::AgentRunRegistry;
use crate::shared::ports::PortError;
use orch_domain::{AgentRunId, AgentRunSnapshot, CardId, ProjectId};

/// Loads a run snapshot scoped to a project card.
pub struct GetCardRunSnapshotQuery {
    pub project_id: String,
    pub card_id: String,
    pub run_id: String,
}

/// Snapshot belonging to the requested card.
pub struct GetCardRunSnapshotOutput {
    pub snapshot: AgentRunSnapshot,
}

/// Validates run scope and returns the latest snapshot.
pub struct GetCardRunSnapshotHandler<'a> {
    runs: &'a dyn AgentRunRegistry,
}

impl<'a> GetCardRunSnapshotHandler<'a> {
    #[must_use]
    pub const fn new(runs: &'a dyn AgentRunRegistry) -> Self {
        Self { runs }
    }

    pub async fn handle(
        &self,
        query: GetCardRunSnapshotQuery,
    ) -> Result<GetCardRunSnapshotOutput, PortError> {
        let project_id =
            ProjectId::new(query.project_id).map_err(|e| PortError::Validation(e.to_string()))?;
        let card_id =
            CardId::new(query.card_id).map_err(|e| PortError::Validation(e.to_string()))?;
        let run_id =
            AgentRunId::new(query.run_id).map_err(|e| PortError::Validation(e.to_string()))?;
        let snapshot = self
            .runs
            .get(&project_id, &run_id)
            .await?
            .ok_or_else(|| PortError::NotFound("run not found".to_owned()))?;
        if snapshot.card_id() != &card_id {
            return Err(PortError::NotFound("run not found".to_owned()));
        }
        Ok(GetCardRunSnapshotOutput { snapshot })
    }
}
