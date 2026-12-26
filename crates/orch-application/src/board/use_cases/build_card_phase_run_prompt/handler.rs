//! Loads card context and builds the phase-run agent prompt.

use orch_domain::{AgentQuestionStatus, CardId, CardJourneyStep, CardPhase, ProjectId};

use super::output::BuildCardPhaseRunPromptOutput;
use super::query::BuildCardPhaseRunPromptQuery;
use crate::board::card_phase_prompt::{
    AnsweredQaEntry, CardPhasePromptContext, CardPhasePromptContextParams, build_card_phase_prompt,
};
use crate::board::ports::{BoardRepository, CardArtifactStore};
use crate::flow::ports::AgentQuestionRepository;
use crate::shared::ports::PortError;

/// Assembles the default prompt for starting a card phase agent run.
pub struct BuildCardPhaseRunPromptHandler<'a> {
    boards: &'a dyn BoardRepository,
    artifacts: &'a dyn CardArtifactStore,
    questions: &'a dyn AgentQuestionRepository,
}

impl<'a> BuildCardPhaseRunPromptHandler<'a> {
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
        query: BuildCardPhaseRunPromptQuery,
    ) -> Result<BuildCardPhaseRunPromptOutput, PortError> {
        let project_id =
            ProjectId::new(query.project_id).map_err(|e| PortError::Validation(e.to_string()))?;
        let card_id =
            CardId::new(query.card_id).map_err(|e| PortError::Validation(e.to_string()))?;
        let board = self.boards.load(&project_id).await?;
        let card = board
            .card(&card_id)
            .ok_or_else(|| PortError::Validation("card not found".to_owned()))?
            .clone();
        let phase = match query.phase.as_deref() {
            Some(token) => CardPhase::from_str_token(token)
                .ok_or_else(|| PortError::Validation("invalid phase".to_owned()))?,
            None => card.phase(),
        };
        let journey_step = CardJourneyStep::from_card_phase(phase);
        let constitution_md =
            read_optional(self.artifacts, &project_id, &card, "constitution.md").await;
        let spec_md = read_optional(self.artifacts, &project_id, &card, "spec.md").await;
        let plan_md = read_optional(self.artifacts, &project_id, &card, "plan.md").await;
        let tasks_md = read_optional(self.artifacts, &project_id, &card, "tasks.md").await;
        let phase_prompt_md =
            read_optional(self.artifacts, &project_id, &card, "prompts/phase.md").await;
        let review_md = read_optional(self.artifacts, &project_id, &card, "review.md").await;
        let answered_qas = load_answered_qas(self.questions, &project_id, &card_id).await?;
        let context = CardPhasePromptContext::from_params(CardPhasePromptContextParams {
            card,
            phase,
            journey_step,
            constitution_md,
            spec_md,
            plan_md,
            tasks_md,
            phase_prompt_md,
            review_md,
            answered_qas,
        });
        let prompt = build_card_phase_prompt(&context);
        Ok(BuildCardPhaseRunPromptOutput { prompt })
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
