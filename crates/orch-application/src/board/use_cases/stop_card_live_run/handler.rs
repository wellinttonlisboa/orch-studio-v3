use orch_domain::{AgentRunStatus, CardId, CardStatus, ProjectId};

use super::output::StopCardLiveRunOutput;
use super::query::StopCardLiveRunQuery;
use crate::board::ports::{AgentRunExecutor, AgentRunRegistry, BoardRepository};
use crate::shared::ports::PortError;

pub struct StopCardLiveRunHandler<'a> {
    boards: &'a dyn BoardRepository,
    executor: &'a dyn AgentRunExecutor,
    runs: &'a dyn AgentRunRegistry,
}

impl<'a> StopCardLiveRunHandler<'a> {
    #[must_use]
    pub const fn new(
        boards: &'a dyn BoardRepository,
        executor: &'a dyn AgentRunExecutor,
        runs: &'a dyn AgentRunRegistry,
    ) -> Self {
        Self { boards, executor, runs }
    }

    pub async fn handle(
        &self,
        query: StopCardLiveRunQuery,
    ) -> Result<StopCardLiveRunOutput, PortError> {
        let project_id =
            ProjectId::new(query.project_id).map_err(|e| PortError::Validation(e.to_string()))?;
        let card_id =
            CardId::new(query.card_id).map_err(|e| PortError::Validation(e.to_string()))?;
        let active = self
            .runs
            .active_for_card(&project_id, &card_id)
            .await?
            .ok_or_else(|| PortError::Validation("no active run".to_owned()))?;
        self.executor.stop(active.id()).await?;
        let mut snapshot = self
            .executor
            .get_snapshot(active.id())
            .await?
            .ok_or_else(|| PortError::Validation("run not found".to_owned()))?;
        snapshot.set_status(AgentRunStatus::Stopped);
        self.runs.upsert(&project_id, snapshot.clone()).await?;
        let mut board = self.boards.load(&project_id).await?;
        if let Some(card) = board.card_mut(&card_id) {
            let _ = card.transition_to(CardStatus::Waiting);
        }
        self.boards.save(&board).await?;
        Ok(StopCardLiveRunOutput { snapshot })
    }
}
