//! Starts an agent CLI run for a card workflow stage.

use crate::agent_profile::use_cases::{ResolveStageExecutionHandler, ResolveStageExecutionQuery};
use crate::agent_run::ports::{AgentRunExecutor, AgentRunRegistry, NewAgentRun};
use crate::board::ports::{BoardRepository, TaskLine, TasksInLine};
use crate::board::use_cases::build_card_run_prompt::{
    BuildCardRunPromptHandler, BuildCardRunPromptQuery,
};
use crate::board::use_cases::start_run_in_edit::{ensure_no_active_run, start_run_in_edit};
use crate::knowledge::services::{Learning, MOST_OF_CARD, Recall};
use crate::project::ports::ProjectRepository;
use crate::shared::ports::PortError;
use crate::worktree::services::CardFolder;
use domain::{
    AgentRunOwner, AgentRunSnapshot, Card, CardId, CardStage, LearnMode, ProjectId, SpecCheck,
    TaskPromptDocuments, compose_task_prompts, next_task_group, recalled_text,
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
    /// In the implementation, one run for each open task, or for the few that go together. The
    /// next run begins when one finishes its tasks.
    pub each_task: bool,
    /// Agent for this run only; defaults to the one of the stage.
    pub profile_slug: Option<String>,
    /// CLI for this run only; defaults to the one of the agent.
    pub provider_slug: Option<String>,
    /// Optional prompt override.
    pub prompt: Option<String>,
    /// Model for this run only; defaults to the one of the agent.
    pub model_id: Option<String>,
    /// Effort for this run only; defaults to the one of the agent.
    pub reasoning_effort: Option<String>,
    /// What the agent may do without asking, when the person picked it.
    pub permission_ceiling: Option<String>,
    /// Extra roots for this run, such as a producer worktree mounted read-only.
    pub extra_roots: Vec<domain::AdditionalRoot>,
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
    /// Tasks that go one after the other.
    pub line: &'a dyn TaskLine,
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
        // Whatever was in line, a person decided something else now.
        self.line.take(&project_id, &card_id);
        let one_by_one = query.each_task && stage == CardStage::Implement;
        let one_by_one = one_by_one && check.is_none() && query.prompt.is_none();
        let only = if one_by_one { self.next_tasks(&project_id, card).await? } else { Vec::new() };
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
                    only: only.clone(),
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
                profile_slug: query.profile_slug.clone(),
                provider_slug: query.provider_slug.clone(),
            })
            .await?;
        if check.is_some() {
            execution.settings = execution.settings.read_only();
        } else if query.model_id.is_some()
            || query.reasoning_effort.is_some()
            || query.permission_ceiling.is_some()
        {
            let ceiling = match query.permission_ceiling.as_deref() {
                Some(token) => {
                    domain::PermissionCeiling::from_str_token(token).map_err(PortError::rejected)?
                }
                None => execution.settings.permission_ceiling(),
            };
            let model = query.model_id.as_deref().and_then(|own| domain::ModelId::new(own).ok());
            let effort = query
                .reasoning_effort
                .as_deref()
                .and_then(|own| domain::ReasoningEffort::from_str_token(own).ok());
            execution.settings = domain::AgentExecutionSettings::for_choice(ceiling, model, effort);
        }
        let mut task = execution.into_task(prompt);
        task.additional_roots.extend(query.extra_roots);
        let id = self.executor.next_id()?;
        if !only.is_empty() {
            // Before it begins: a fast agent may end before this returns.
            let line = TasksInLine {
                run: id.clone(),
                tasks: only,
                profile_slug: query.profile_slug,
                provider_slug: query.provider_slug,
            };
            self.line.put(&project_id, &card_id, line);
        }
        let owner = AgentRunOwner::Card(card_id.clone());
        let snapshot = start_run_in_edit(
            edit,
            self.executor,
            NewAgentRun {
                id,
                project_id: project_id.clone(),
                owner: owner.clone(),
                stage: Some(stage),
                working_directory,
                task,
            },
        )
        .await;
        if snapshot.is_err() {
            self.line.take(&project_id, &card_id);
        }
        let snapshot = snapshot?;
        self.recall.used(&project_id, &owner, &recalled).await;
        Ok(StartCardRunOutput { snapshot })
    }

    async fn next_tasks(
        &self,
        project_id: &ProjectId,
        card: &Card,
    ) -> Result<Vec<String>, PortError> {
        let tasks = self.prompts.artifacts.read(project_id, card, "tasks.md").await?;
        let documents = TaskPromptDocuments { tasks: &tasks, ..TaskPromptDocuments::default() };
        let tasks = compose_task_prompts(documents).map_err(PortError::rejected)?;
        Ok(next_task_group(&tasks).iter().map(|own| own.id.clone()).collect())
    }
}

fn query_stage(token: Option<&str>) -> Result<Option<CardStage>, PortError> {
    let parsed = token.map(|token| {
        CardStage::from_str_token(token)
            .ok_or_else(|| PortError::invalid("request.invalid_value", ""))
    });
    parsed.transpose()
}
