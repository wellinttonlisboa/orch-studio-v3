//! [`StartCardPhaseRunHandler`].

use orch_domain::{CardId, CardPhase, CardStatus, ProjectId};

use super::output::StartCardPhaseRunOutput;
use super::query::StartCardPhaseRunQuery;
use crate::board::ports::{AgentRunExecutor, AgentRunRegistry, BoardRepository};
use crate::project::ports::ProjectRepository;
use crate::shared::ports::PortError;

/// Starts an agent CLI run for a card phase.
pub struct StartCardPhaseRunHandler<'a> {
    projects: &'a dyn ProjectRepository,
    boards: &'a dyn BoardRepository,
    executor: &'a dyn AgentRunExecutor,
    runs: &'a dyn AgentRunRegistry,
}

impl<'a> StartCardPhaseRunHandler<'a> {
    #[must_use]
    pub const fn new(
        projects: &'a dyn ProjectRepository,
        boards: &'a dyn BoardRepository,
        executor: &'a dyn AgentRunExecutor,
        runs: &'a dyn AgentRunRegistry,
    ) -> Self {
        Self { projects, boards, executor, runs }
    }

    pub async fn handle(
        &self,
        query: StartCardPhaseRunQuery,
    ) -> Result<StartCardPhaseRunOutput, PortError> {
        let project_id =
            ProjectId::new(query.project_id).map_err(|e| PortError::Validation(e.to_string()))?;
        let card_id =
            CardId::new(query.card_id).map_err(|e| PortError::Validation(e.to_string()))?;
        let project = self
            .projects
            .find_by_id(&project_id)
            .await?
            .ok_or_else(|| PortError::Validation("project not found".to_owned()))?;
        if self.runs.active_for_card(&project_id, &card_id).await?.is_some() {
            return Err(PortError::Validation("card already has active run".to_owned()));
        }
        let mut board = self.boards.load(&project_id).await?;
        let card = board
            .card_mut(&card_id)
            .ok_or_else(|| PortError::Validation("card not found".to_owned()))?;
        let phase = match query.phase.as_deref() {
            Some(token) => CardPhase::from_str_token(token)
                .ok_or_else(|| PortError::Validation("invalid phase".to_owned()))?,
            None => card.phase(),
        };
        card.set_phase(phase).map_err(|e| PortError::Validation(e.to_string()))?;
        card.transition_to(CardStatus::WithAgent)
            .map_err(|e| PortError::Validation(e.to_string()))?;
        let prompt = query.prompt.unwrap_or_else(|| {
            format!("orch phase {} for card {}", phase.as_str(), card_id.as_str())
        });
        let card_snapshot = card.clone();
        self.boards.save(&board).await?;
        let snapshot = self
            .executor
            .start(
                &project_id,
                &card_snapshot,
                phase,
                &query.provider_slug,
                project.path().as_str(),
                &prompt,
            )
            .await?;
        self.runs.upsert(&project_id, snapshot.clone()).await?;
        Ok(StartCardPhaseRunOutput { snapshot })
    }
}
