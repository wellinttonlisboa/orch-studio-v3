//! Build card stage run prompt use case.

use crate::board::card_stage_prompt::{
    AnsweredQaEntry, CardStagePromptContext, CardStagePromptContextParams, build_card_stage_prompt,
};
use crate::board::ports::{BoardRepository, CardArtifactStore};
use crate::flow::ports::AgentQuestionRepository;
use crate::shared::ports::PortError;
use orch_domain::{AgentQuestionStatus, CardId, CardStage, ProjectId};

/// Builds the agent prompt for a card stage run.
pub struct BuildCardRunPromptQuery {
    /// Project id.
    pub project_id: String,
    /// Card id.
    pub card_id: String,
    /// Optional stage token; defaults to the card's current stage.
    pub stage: Option<String>,
}

/// Generated agent prompt text.
pub struct BuildCardRunPromptOutput {
    /// Full prompt passed to the agent CLI.
    pub prompt: String,
}

/// Assembles the default prompt for starting a card stage agent run.
pub struct BuildCardRunPromptHandler<'a> {
    boards: &'a dyn BoardRepository,
    artifacts: &'a dyn CardArtifactStore,
    questions: &'a dyn AgentQuestionRepository,
}

impl<'a> BuildCardRunPromptHandler<'a> {
    #[must_use]
    pub const fn new(
        boards: &'a dyn BoardRepository,
        artifacts: &'a dyn CardArtifactStore,
        questions: &'a dyn AgentQuestionRepository,
    ) -> Self {
        Self { boards, artifacts, questions }
    }

    pub async fn handle(
        &self,
        query: BuildCardRunPromptQuery,
    ) -> Result<BuildCardRunPromptOutput, PortError> {
        let project_id =
            ProjectId::new(query.project_id).map_err(|e| PortError::Validation(e.to_string()))?;
        let card_id =
            CardId::new(query.card_id).map_err(|e| PortError::Validation(e.to_string()))?;
        let board = self.boards.load(&project_id).await?;
        let card = board
            .card(&card_id)
            .ok_or_else(|| PortError::Validation("card not found".to_owned()))?
            .clone();
        let stage = match query.stage.as_deref() {
            Some(token) => CardStage::from_str_token(token)
                .ok_or_else(|| PortError::Validation("invalid stage".to_owned()))?,
            None => card.stage(),
        };
        let constitution_md =
            read_optional(self.artifacts, &project_id, &card, "constitution.md").await;
        let spec_md = read_optional(self.artifacts, &project_id, &card, "spec.md").await;
        let plan_md = read_optional(self.artifacts, &project_id, &card, "plan.md").await;
        let tasks_md = read_optional(self.artifacts, &project_id, &card, "tasks.md").await;
        let stage_prompt_md =
            read_optional(self.artifacts, &project_id, &card, "prompts/phase.md").await;
        let review_md = read_optional(self.artifacts, &project_id, &card, "review.md").await;
        let answered_qas = load_answered_qas(self.questions, &project_id, &card_id).await?;
        let context = CardStagePromptContext::from_params(CardStagePromptContextParams {
            card,
            stage,
            constitution_md,
            spec_md,
            plan_md,
            tasks_md,
            stage_prompt_md,
            review_md,
            answered_qas,
        });
        let prompt = build_card_stage_prompt(&context);
        Ok(BuildCardRunPromptOutput { prompt })
    }
}

async fn read_optional(
    artifacts: &dyn CardArtifactStore,
    project_id: &ProjectId,
    card: &orch_domain::Card,
    path: &str,
) -> Option<String> {
    artifacts.read(project_id, card, path).await.ok()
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
