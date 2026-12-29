//! Starts an agent CLI run for a card workflow stage.

use crate::agent_profile::use_cases::{ResolveStageExecutionHandler, ResolveStageExecutionQuery};
use crate::agent_run::ports::{AgentRunExecutor, AgentRunRegistry, NewAgentRun};
use crate::board::ports::BoardRepository;
use crate::board::use_cases::build_card_run_prompt::{
    BuildCardRunPromptHandler, BuildCardRunPromptQuery,
};
use crate::board::use_cases::start_run_in_edit::{ensure_no_active_run, start_run_in_edit};
use crate::knowledge::services::{Learning, MOST_OF_CARD, Recall};
use crate::project::ports::ProjectRepository;
use crate::shared::ports::PortError;
use crate::worktree::services::CardFolder;
use domain::{
    AgentRunOwner, AgentRunSnapshot, CardId, CardStage, LearnMode, ProjectId, SpecCheck,
    recalled_text,
};

/// Starts an agent CLI run for the card's current or requested stage.
pub struct StartCardRunQuery {
    /// Project id.
    pub project_id: String,
    /// Card id.
    pub card_id: String,
    /// Optional stage token; defaults to card's current stage.
    pub stage: Option<String>,
    /// Token of a check, to only look at what was done. The card stays in its stage.
    pub check: Option<String>,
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
    /// Registered projects.
    pub projects: &'a dyn ProjectRepository,
    /// Where the card is.
    pub boards: &'a dyn BoardRepository,
    /// Writes what the agent is asked for.
    pub prompts: BuildCardRunPromptHandler<'a>,
    /// Starts the agent.
    pub executor: &'a dyn AgentRunExecutor,
    /// Agents that work now.
    pub runs: &'a dyn AgentRunRegistry,
    /// Which agent does the stage.
    pub execution: ResolveStageExecutionHandler<'a>,
    /// Where it works.
    pub folders: CardFolder<'a>,
    /// Reminds the agent of what is known about the project.
    pub recall: Recall<'a>,
    /// Asks the agent what is worth to know the next time.
    pub learning: Learning<'a>,
}

impl StartCardRunHandler<'_> {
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
        let check = query.check.as_deref().map(|token| {
            SpecCheck::from_str_token(token)
                .ok_or_else(|| PortError::invalid("request.invalid_value", ""))
        });
        let check = check.transpose()?;
        let stage = check.map(SpecCheck::stage).or(query_stage(query.stage.as_deref())?);
        let stage = stage.unwrap_or_else(|| card.stage());
        if stage == CardStage::Done {
            let subject = card.title().to_owned();
            return Err(PortError::Refused { code: ALREADY_DELIVERED, subject });
        }
        ensure_no_active_run(self.runs, &project_id, &card_id, card.title()).await?;
        // Making a folder may ask the server, and nobody should wait for the board meanwhile.
        let working_directory = self.folders.for_agent(&project, &card_id, stage).await?;
        let request = format!("{}\n{}", card.title(), card.description());
        // A prompt of the person goes as it is.
        let recalled = if query.prompt.is_none() {
            self.recall.about(&project, &request, &[]).await
        } else {
            Vec::new()
        };
        let mut edit = self.boards.edit(&project_id).await?;
        let card = edit
            .board_mut()
            .card_mut(&card_id)
            .ok_or_else(|| PortError::missing("card.not_found", ""))?;
        ensure_no_active_run(self.runs, &project_id, &card_id, card.title()).await?;
        if check.is_none() {
            card.go_to(stage);
        }
        let prompt = if let Some(prompt) = query.prompt {
            prompt
        } else {
            let built = self
                .prompts
                .handle(BuildCardRunPromptQuery {
                    project_id: project_id.as_str().to_owned(),
                    card_id: card_id.as_str().to_owned(),
                    stage: Some(stage.as_str().to_owned()),
                    check,
                })
                .await?;
            let mut prompt = recalled_text(&recalled) + &built.prompt;
            if check.is_none() && self.learning.mode(&project_id).await? != LearnMode::Never {
                let request = self.learning.request(&project_id, MOST_OF_CARD).await?;
                prompt = format!("{prompt}\n## When the work is done\n\n{request}\n");
            }
            prompt
        };
        let mut execution = self
            .execution
            .handle(ResolveStageExecutionQuery {
                project_id: project_id.as_str().to_owned(),
                card_id: card_id.clone(),
                stage,
                profile_slug: query.profile_slug,
                provider_slug: query.provider_slug,
            })
            .await?;
        if check.is_some() {
            execution.settings = execution.settings.read_only();
        }
        let task = execution.into_task(prompt);
        let owner = AgentRunOwner::Card(card_id);
        let snapshot = start_run_in_edit(
            edit,
            self.executor,
            NewAgentRun {
                id: self.executor.next_id()?,
                project_id: project_id.clone(),
                owner: owner.clone(),
                stage: Some(stage),
                working_directory,
                task,
            },
        )
        .await?;
        self.recall.used(&project_id, &owner, &recalled).await;
        Ok(StartCardRunOutput { snapshot })
    }
}

fn query_stage(token: Option<&str>) -> Result<Option<CardStage>, PortError> {
    let parsed = token.map(|token| {
        CardStage::from_str_token(token)
            .ok_or_else(|| PortError::invalid("request.invalid_value", ""))
    });
    parsed.transpose()
}
