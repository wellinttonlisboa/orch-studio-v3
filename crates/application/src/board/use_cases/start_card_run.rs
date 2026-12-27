//! Starts an agent CLI run for a card workflow stage.

use crate::agent_profile::use_cases::{ResolveStageExecutionHandler, ResolveStageExecutionQuery};
use crate::agent_run::ports::{AgentRunExecutor, AgentRunRegistry, NewAgentRun};
use crate::board::ports::BoardRepository;
use crate::board::use_cases::build_card_run_prompt::{
    BuildCardRunPromptHandler, BuildCardRunPromptQuery,
};
use crate::board::use_cases::start_run_in_edit::{ensure_no_active_run, start_run_in_edit};
use crate::project::ports::ProjectRepository;
use crate::shared::ports::PortError;
use crate::worktree::services::CardFolder;
use domain::{AgentRunOwner, AgentRunSnapshot, CardId, CardStage, ProjectId};

/// Starts an agent CLI run for the card's current or requested stage.
pub struct StartCardRunQuery {
    /// Project id.
    pub project_id: String,
    /// Card id.
    pub card_id: String,
    /// Optional stage token; defaults to card's current stage.
    pub stage: Option<String>,
    /// Agent for this run only; defaults to the one of the stage.
    pub profile_slug: Option<String>,
    /// CLI for this run only; defaults to the one of the agent.
    pub provider_slug: Option<String>,
    /// Optional prompt override.
    pub prompt: Option<String>,
}

/// Started agent run snapshot.
pub struct StartCardRunOutput {
    /// Live run snapshot.
    pub snapshot: AgentRunSnapshot,
}

/// Code of a run refused because there is nothing left to do on the card.
const ALREADY_DELIVERED: &str = "card.already_delivered";

/// Starts an agent CLI run for a card stage.
pub struct StartCardRunHandler<'a> {
    projects: &'a dyn ProjectRepository,
    boards: &'a dyn BoardRepository,
    prompts: BuildCardRunPromptHandler<'a>,
    executor: &'a dyn AgentRunExecutor,
    runs: &'a dyn AgentRunRegistry,
    execution: ResolveStageExecutionHandler<'a>,
    folders: CardFolder<'a>,
}

impl<'a> StartCardRunHandler<'a> {
    #[must_use]
    pub const fn new(
        projects: &'a dyn ProjectRepository,
        boards: &'a dyn BoardRepository,
        prompts: BuildCardRunPromptHandler<'a>,
        executor: &'a dyn AgentRunExecutor,
        runs: &'a dyn AgentRunRegistry,
        execution: ResolveStageExecutionHandler<'a>,
        folders: CardFolder<'a>,
    ) -> Self {
        Self { projects, boards, prompts, executor, runs, execution, folders }
    }

    pub async fn handle(&self, query: StartCardRunQuery) -> Result<StartCardRunOutput, PortError> {
        let project_id = ProjectId::new(query.project_id).map_err(PortError::rejected)?;
        let card_id = CardId::new(query.card_id).map_err(PortError::rejected)?;
        let project = self
            .projects
            .find_by_id(&project_id)
            .await?
            .ok_or_else(|| PortError::missing("project.not_found", ""))?;
        let board = self.boards.load(&project_id).await?;
        let card = board.card(&card_id).ok_or_else(|| PortError::missing("card.not_found", ""))?;
        let stage = match query.stage.as_deref() {
            Some(token) => CardStage::from_str_token(token)
                .ok_or_else(|| PortError::invalid("request.invalid_value", ""))?,
            None => card.stage(),
        };
        if stage == CardStage::Done {
            let subject = card.title().to_owned();
            return Err(PortError::Refused { code: ALREADY_DELIVERED, subject });
        }
        ensure_no_active_run(self.runs, &project_id, &card_id, card.title()).await?;
        // Making a folder may ask the server, and nobody should wait for the board meanwhile.
        let working_directory = self.folders.for_agent(&project, &card_id, stage).await?;
        let mut edit = self.boards.edit(&project_id).await?;
        let card = edit
            .board_mut()
            .card_mut(&card_id)
            .ok_or_else(|| PortError::missing("card.not_found", ""))?;
        ensure_no_active_run(self.runs, &project_id, &card_id, card.title()).await?;
        card.go_to(stage).map_err(PortError::rejected)?;
        let prompt = if let Some(prompt) = query.prompt {
            prompt
        } else {
            let built = self
                .prompts
                .handle(BuildCardRunPromptQuery {
                    project_id: project_id.as_str().to_owned(),
                    card_id: card_id.as_str().to_owned(),
                    stage: Some(stage.as_str().to_owned()),
                })
                .await?;
            built.prompt
        };
        let task = self
            .execution
            .handle(ResolveStageExecutionQuery {
                project_id: project_id.as_str().to_owned(),
                stage,
                profile_slug: query.profile_slug,
                provider_slug: query.provider_slug,
            })
            .await?
            .into_task(prompt);
        let snapshot = start_run_in_edit(
            edit,
            self.executor,
            NewAgentRun {
                id: self.executor.next_id()?,
                project_id,
                owner: AgentRunOwner::Card(card_id),
                stage: Some(stage),
                working_directory,
                task,
            },
        )
        .await?;
        Ok(StartCardRunOutput { snapshot })
    }
}
