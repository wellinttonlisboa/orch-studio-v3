//! Build card stage run prompt use case.

use crate::board::card_stage_prompt::{
    AnsweredQaEntry, CONTRACTS, CardStagePromptContext, PromptDocument, TaskGuidance,
    build_card_stage_prompt, reads_contracts, stage_documents,
};
use crate::board::ports::{BoardRepository, CardArtifactStore};
use crate::flow::ports::AgentQuestionRepository;
use crate::issue::ports::CardIssueRepository;
use crate::sdd::ports::SpecKitStore;
use crate::shared::ports::PortError;
use crate::worktree::ports::CardWorktreeSpecRepository;
use domain::{
    AgentQuestionStatus, CHECKLIST_PATH, Card, CardId, CardStage, CardWorktreeSpec, IssueComment,
    ProjectId, SpecCheck, TaskPrompt, TaskPromptDocuments, compose_task_prompts,
};

/// Builds the agent prompt for a card stage run.
pub struct BuildCardRunPromptQuery {
    /// Project id.
    pub project_id: String,
    /// Card id.
    pub card_id: String,
    /// Optional stage token; defaults to the card's current stage.
    pub stage: Option<String>,
    /// The check, for a run that only looks at what was done.
    pub check: Option<SpecCheck>,
    /// Ids of the only tasks of the run. Empty for all the open ones.
    pub only: Vec<String>,
}

/// Generated agent prompt text.
pub struct BuildCardRunPromptOutput {
    /// Full prompt passed to the agent CLI.
    pub prompt: String,
}

/// Assembles the default prompt for starting a card stage agent run.
pub struct BuildCardRunPromptHandler<'a> {
    /// Where the card is.
    pub boards: &'a dyn BoardRepository,
    /// Its documents.
    pub artifacts: &'a dyn CardArtifactStore,
    /// What the project keeps beside them.
    pub specs: &'a dyn SpecKitStore,
    /// What agents asked and people answered.
    pub questions: &'a dyn AgentQuestionRepository,
    /// Issues of the cards.
    pub card_issues: &'a dyn CardIssueRepository,
    /// Where the branch of the card began.
    pub worktree_specs: &'a dyn CardWorktreeSpecRepository,
}

impl BuildCardRunPromptHandler<'_> {
    pub async fn handle(
        &self,
        query: BuildCardRunPromptQuery,
    ) -> Result<BuildCardRunPromptOutput, PortError> {
        let project_id = ProjectId::new(query.project_id).map_err(PortError::rejected)?;
        let card_id = CardId::new(query.card_id).map_err(PortError::rejected)?;
        let board = self.boards.load(&project_id).await?;
        let card =
            board.card(&card_id).ok_or_else(|| PortError::missing("card.not_found", ""))?.clone();
        let stage = match query.stage.as_deref() {
            Some(token) => CardStage::from_str_token(token)
                .ok_or_else(|| PortError::invalid("request.invalid_value", ""))?,
            None => card.stage(),
        };
        let check = query.check;
        let mut documents = self.documents(&project_id, &card, stage).await?;
        if check == Some(SpecCheck::Checklist) {
            let text = self.artifacts.read(&project_id, &card, CHECKLIST_PATH).await?;
            documents.push(PromptDocument { name: CHECKLIST_PATH.to_owned(), text });
        }
        let mut tasks = Vec::new();
        if stage == CardStage::Implement && check.is_none() {
            tasks = open_tasks(&documents)?;
            if !query.only.is_empty() {
                tasks.retain(|own| query.only.contains(&own.id));
            }
        }
        let guidance = self.guidance(&project_id, &card, &tasks).await?;
        let context = CardStagePromptContext {
            stage,
            check,
            constitution: self.specs.read_constitution(&project_id).await?,
            answered_qas: load_answered_qas(self.questions, &project_id, &card_id).await?,
            issue_comments: self.issue_comments(&project_id, &card_id, stage).await?,
            base: if stage == CardStage::Review || check == Some(SpecCheck::Converge) {
                Some(self.base(&project_id, &card_id).await?)
            } else {
                None
            },
            documents,
            guidance,
            only: if query.only.is_empty() { Vec::new() } else { tasks },
            card,
        };
        Ok(BuildCardRunPromptOutput { prompt: build_card_stage_prompt(&context) })
    }

    async fn documents(
        &self,
        project_id: &ProjectId,
        card: &Card,
        stage: CardStage,
    ) -> Result<Vec<PromptDocument>, PortError> {
        let mut names: Vec<String> =
            stage_documents(stage).iter().map(|own| (*own).to_owned()).collect();
        if reads_contracts(stage) {
            let all = self.specs.list_artifacts(project_id, card).await?;
            let paths = all.into_iter().map(|own| own.relative_path);
            names.extend(paths.filter(|path| path.starts_with(CONTRACTS)));
        }
        let mut documents = Vec::new();
        for name in names {
            // One that is not text says nothing to an agent.
            let text = self.artifacts.read(project_id, card, &name).await.unwrap_or_default();
            documents.push(PromptDocument { name, text });
        }
        Ok(documents)
    }

    /// What people wrote for these tasks.
    async fn guidance(
        &self,
        project_id: &ProjectId,
        card: &Card,
        tasks: &[TaskPrompt],
    ) -> Result<Vec<TaskGuidance>, PortError> {
        let mut guidance = Vec::new();
        for task in tasks {
            let text = self.artifacts.read(project_id, card, &task.guidance_path()).await?;
            if !text.trim().is_empty() {
                guidance.push(TaskGuidance { task: task.id.clone(), text });
            }
        }
        Ok(guidance)
    }

    /// The spec takes what matters in them; later stages read the spec.
    async fn issue_comments(
        &self,
        project_id: &ProjectId,
        card_id: &CardId,
        stage: CardStage,
    ) -> Result<Vec<IssueComment>, PortError> {
        if stage != CardStage::Specify {
            return Ok(Vec::new());
        }
        let issue = self.card_issues.find(project_id, card_id).await?;
        Ok(issue.and_then(|own| own.used).map_or_else(Vec::new, |own| own.comments))
    }

    /// A card without a branch of its own changed what is not committed yet.
    async fn base(&self, project_id: &ProjectId, card_id: &CardId) -> Result<String, PortError> {
        let spec = self.worktree_specs.find_by_card(project_id, card_id).await?;
        let own = spec.as_ref().filter(|own| own.materialized()).map(CardWorktreeSpec::base_sha);
        Ok(own.filter(|own| !own.is_empty()).unwrap_or("HEAD").to_owned())
    }
}

fn open_tasks(documents: &[PromptDocument]) -> Result<Vec<TaskPrompt>, PortError> {
    let tasks = documents.iter().find(|own| own.name == "tasks.md");
    let tasks = tasks.map_or("", |own| own.text.as_str());
    let documents = TaskPromptDocuments { tasks, ..TaskPromptDocuments::default() };
    let mut tasks = compose_task_prompts(documents).map_err(PortError::rejected)?;
    tasks.retain(|own| !own.checked);
    Ok(tasks)
}

async fn load_answered_qas(
    questions: &dyn AgentQuestionRepository,
    project_id: &ProjectId,
    card_id: &CardId,
) -> Result<Vec<AnsweredQaEntry>, PortError> {
    let mut out = Vec::new();
    for question in questions.list(project_id).await? {
        if question.card_id() != card_id {
            continue;
        }
        if question.status() != AgentQuestionStatus::Answered {
            continue;
        }
        if let Some(answer) = question.answer() {
            out.push(AnsweredQaEntry::new(question.prompt().to_owned(), answer.to_owned()));
        }
    }
    Ok(out)
}
