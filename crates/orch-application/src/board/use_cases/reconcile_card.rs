//! Reconcile card orchestration state.

use crate::board::ports::BoardRepository;
use crate::board::situation::CardSituationReader;
use crate::shared::ports::PortError;
use orch_domain::{CardId, CardStage, HumanGate, NextCardActivity, ProjectId};

/// Loads reconciliation state for a project card.
pub struct ReconcileCardQuery {
    /// Project id.
    pub project_id: String,
    /// Card id.
    pub card_id: String,
}

/// Planner result for a card.
pub struct ReconcileCardOutput {
    /// Current stage.
    pub stage: CardStage,
    /// Active stages for the card track.
    pub active_stages: Vec<CardStage>,
    /// Skipped stages for the card track.
    pub skipped_stages: Vec<CardStage>,
    /// Artifact presence flags.
    pub has_spec: bool,
    pub has_plan: bool,
    pub has_tasks: bool,
    pub has_prompts: bool,
    /// Pending human gate if next activity awaits approval.
    pub pending_gate: Option<HumanGate>,
    /// Recommended next activity.
    pub next_activity: NextCardActivity,
}

/// Computes the next orchestration activity for a card.
pub struct ReconcileCardHandler<'a> {
    boards: &'a dyn BoardRepository,
    situations: CardSituationReader<'a>,
}

impl<'a> ReconcileCardHandler<'a> {
    #[must_use]
    pub const fn new(boards: &'a dyn BoardRepository, situations: CardSituationReader<'a>) -> Self {
        Self { boards, situations }
    }

    pub async fn handle(
        &self,
        query: ReconcileCardQuery,
    ) -> Result<ReconcileCardOutput, PortError> {
        let project_id =
            ProjectId::new(query.project_id).map_err(|e| PortError::Validation(e.to_string()))?;
        let card_id =
            CardId::new(query.card_id).map_err(|e| PortError::Validation(e.to_string()))?;
        let board = self.boards.load(&project_id).await?;
        let card = board
            .card(&card_id)
            .ok_or_else(|| PortError::Validation("card not found".to_owned()))?;
        let situation = self.situations.of_project(&project_id).await?.of(card).await?;
        let track = card.flow_track();
        Ok(ReconcileCardOutput {
            stage: card.stage(),
            active_stages: track.active_stages(),
            skipped_stages: track.skipped_stages(),
            has_spec: situation.artifacts.spec_md,
            has_plan: situation.artifacts.plan_md,
            has_tasks: situation.artifacts.tasks_md,
            has_prompts: situation.artifacts.prompts_dir,
            pending_gate: situation.pending_gate,
            next_activity: situation.next_activity,
        })
    }
}
