//! [`StartCardPhaseRunHandler`].

use orch_domain::{AgentTask, CardId, CardPhase, CardStatus, ProjectId, StageBinding};

use super::output::StartCardPhaseRunOutput;
use super::query::StartCardPhaseRunQuery;
use crate::agent_profile::use_cases::{ResolveStageExecutionHandler, ResolveStageExecutionQuery};
use crate::board::ports::{AgentRunExecutor, AgentRunRegistry, BoardRepository, CardArtifactStore};
use crate::board::use_cases::build_card_phase_run_prompt::{
    BuildCardPhaseRunPromptHandler, BuildCardPhaseRunPromptQuery,
};
use crate::flow::ports::AgentQuestionRepository;
use crate::project::ports::ProjectRepository;
use crate::shared::ports::PortError;

/// Starts an agent CLI run for a card phase.
pub struct StartCardPhaseRunHandler<'a> {
    projects: &'a dyn ProjectRepository,
    boards: &'a dyn BoardRepository,
    artifacts: &'a dyn CardArtifactStore,
    questions: &'a dyn AgentQuestionRepository,
    executor: &'a dyn AgentRunExecutor,
    runs: &'a dyn AgentRunRegistry,
    execution: ResolveStageExecutionHandler<'a>,
}

impl<'a> StartCardPhaseRunHandler<'a> {
    #[must_use]
    pub const fn new(
        projects: &'a dyn ProjectRepository,
        boards: &'a dyn BoardRepository,
        artifacts: &'a dyn CardArtifactStore,
        questions: &'a dyn AgentQuestionRepository,
        executor: &'a dyn AgentRunExecutor,
        runs: &'a dyn AgentRunRegistry,
        execution: ResolveStageExecutionHandler<'a>,
    ) -> Self {
        Self { projects, boards, artifacts, questions, executor, runs, execution }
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
        let prior_status = card.status();
        card.transition_to(CardStatus::WithAgent)
            .map_err(|e| PortError::Validation(e.to_string()))?;
        let prompt = if let Some(prompt) = query.prompt {
            prompt
        } else {
            let prompt_handler =
                BuildCardPhaseRunPromptHandler::new(self.boards, self.artifacts, self.questions);
            let built = prompt_handler
                .handle(BuildCardPhaseRunPromptQuery {
                    project_id: project_id.as_str().to_owned(),
                    card_id: card_id.as_str().to_owned(),
                    phase: query.phase.clone(),
                })
                .await?;
            built.prompt
        };
        let settings = self
            .execution
            .handle(ResolveStageExecutionQuery {
                project_id: project_id.as_str().to_owned(),
                stage: StageBinding::from_card_phase(phase),
                provider_slug: query.provider_slug.clone(),
            })
            .await?;
        let task = AgentTask { provider_slug: query.provider_slug, prompt, settings };
        let card_snapshot = card.clone();
        self.boards.save(&board).await?;
        let snapshot = match self
            .executor
            .start(&project_id, &card_snapshot, phase, project.path().as_str(), task)
            .await
        {
            Ok(snapshot) => snapshot,
            Err(err) => {
                let mut board = self.boards.load(&project_id).await?;
                if let Some(card) = board.card_mut(&card_id)
                    && card.status() == CardStatus::WithAgent
                {
                    let _ = card.transition_to(prior_status);
                }
                self.boards.save(&board).await?;
                return Err(err);
            }
        };
        self.runs.upsert(&project_id, snapshot.clone()).await?;
        Ok(StartCardPhaseRunOutput { snapshot })
    }
}
