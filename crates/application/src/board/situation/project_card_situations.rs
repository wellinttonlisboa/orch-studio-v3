//! [`ProjectCardSituations`].

use domain::{
    AgentQuestion, AgentRunSnapshot, AgentRunStatus, ApprovalRequest, CHECKLIST_PATH, Card,
    CardChecksPlannerSnapshot, CardReconciliationInput, CardReconciliationPlanner,
    CardReviewPlannerSnapshot, CardRolloutPlannerSnapshot, CardSignals, CardStage,
    NextCardActivity, ProjectId, count_unresolved_clarifications, parse_checklist, parse_tasks_md,
    project_board_column, project_card_stages,
};

use super::card_situation::CardSituation;
use super::card_situation_reader::CardSituationReader;
use crate::shared::ports::PortError;

/// Situations of the cards of one project.
pub struct ProjectCardSituations<'a> {
    pub(super) reader: CardSituationReader<'a>,
    pub(super) project_id: ProjectId,
    pub(super) approvals: Vec<ApprovalRequest>,
    pub(super) questions: Vec<AgentQuestion>,
    pub(super) runs: Vec<AgentRunSnapshot>,
}

impl ProjectCardSituations<'_> {
    /// CLI of the latest run of this card, when one exists.
    #[must_use]
    pub fn last_provider(&self, card: &Card) -> Option<String> {
        self.runs
            .iter()
            .find(|run| run.card_id() == Some(card.id()))
            .map(|run| run.provider_slug().to_owned())
    }

    /// Situation of one card.
    pub async fn of(&self, card: &Card) -> Result<CardSituation, PortError> {
        let project_id = &self.project_id;
        let artifacts = self.reader.artifacts.presence(project_id, card).await?;
        let report = self.reader.reports.load(project_id, card).await?;
        let rollout = if card.stage() == CardStage::Release {
            let record = self.reader.rollouts.load(project_id, card, None).await?;
            CardRolloutPlannerSnapshot::from_record(&record)
        } else {
            CardRolloutPlannerSnapshot::default()
        };
        let last_run = self.last_run(card).map(AgentRunSnapshot::status);
        let next_activity = CardReconciliationPlanner::plan(CardReconciliationInput::new(
            card,
            artifacts,
            last_run,
            self.checks_of(card).await?,
            CardReviewPlannerSnapshot::from_report(&report),
            rollout,
        ));
        let pending_gate = match next_activity {
            NextCardActivity::AwaitHumanGate { gate } => Some(gate),
            // A check comes before the decision and does not hold it.
            NextCardActivity::RunCheck { check } => {
                card.gate_of(check.stage()).filter(|gate| !card.is_gate_approved(*gate))
            }
            _ => None,
        };
        let spec = if artifacts.spec_md {
            self.reader.artifacts.read(project_id, card, "spec.md").await?
        } else {
            String::new()
        };
        let signals = CardSignals {
            agent_waits: self
                .runs
                .iter()
                .any(|run| run.card_id() == Some(card.id()) && run.waits_for_person()),
            agent_running: last_run == Some(AgentRunStatus::Running),
            pending_approval_count: count(&self.approvals, |approval| {
                approval.card_id() == card.id() && approval.blocks_gate()
            }),
            open_question_count: count(&self.questions, |question| {
                question.card_id() == card.id() && question.blocks_gate()
            }),
            unresolved_clarification_count: count_unresolved_clarifications(&spec),
            last_run_failed: last_run == Some(AgentRunStatus::Failed),
            awaiting_human_gate: pending_gate.is_some(),
        };
        let projection = project_board_column(card.stage(), signals);
        let stages = project_card_stages(card, artifacts, projection.needs_you_reason.is_some());
        Ok(CardSituation { artifacts, signals, projection, stages, pending_gate, next_activity })
    }

    /// The checks only matter in the stages that they look at.
    async fn checks_of(&self, card: &Card) -> Result<CardChecksPlannerSnapshot, PortError> {
        if !matches!(card.stage(), CardStage::Plan | CardStage::Tasks | CardStage::Implement) {
            return Ok(CardChecksPlannerSnapshot::default());
        }
        let read = |name| self.reader.artifacts.read(&self.project_id, card, name);
        let checks = self.reader.checks.load(&self.project_id, card).await?;
        let has_checklist = !parse_checklist(&read(CHECKLIST_PATH).await?).is_empty();
        let tasks = parse_tasks_md(&read("tasks.md").await?).map_err(PortError::rejected)?;
        Ok(CardChecksPlannerSnapshot::new(&checks, has_checklist, &tasks))
    }

    /// The run in progress, whatever its stage, or the last one of the current stage. Runs come
    /// newest first.
    #[must_use]
    pub fn last_run(&self, card: &Card) -> Option<&AgentRunSnapshot> {
        let mut own = self.runs.iter().filter(|run| run.card_id() == Some(card.id()));
        own.clone()
            .find(|run| run.status() == AgentRunStatus::Running)
            .or_else(|| own.find(|run| run.stage() == Some(card.stage())))
    }
}

fn count<T>(items: &[T], matches: impl Fn(&T) -> bool) -> u32 {
    u32::try_from(items.iter().filter(|item| matches(item)).count()).unwrap_or(u32::MAX)
}
