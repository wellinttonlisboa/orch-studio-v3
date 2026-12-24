//! [`ReconcileCardHandler`].

use orch_domain::{
    CardId, CardReconciliationInput, CardReconciliationPlanner, CardReviewPlannerSnapshot,
    CardRolloutPlannerSnapshot, HumanGate, NextCardActivity, ProjectId,
};

use super::output::ReconcileCardOutput;
use super::query::ReconcileCardQuery;
use crate::board::ports::{
    AgentRunRegistry, BoardRepository, CardArtifactStore, CardReviewReportStore, CardRolloutStore,
};
use crate::shared::ports::PortError;

/// Computes the next orchestration activity for a card.
pub struct ReconcileCardHandler<'a> {
    boards: &'a dyn BoardRepository,
    artifacts: &'a dyn CardArtifactStore,
    reports: &'a dyn CardReviewReportStore,
    rollouts: &'a dyn CardRolloutStore,
    runs: &'a dyn AgentRunRegistry,
}

impl<'a> ReconcileCardHandler<'a> {
    /// Creates the handler.
    #[must_use]
    pub const fn new(
        boards: &'a dyn BoardRepository,
        artifacts: &'a dyn CardArtifactStore,
        reports: &'a dyn CardReviewReportStore,
        rollouts: &'a dyn CardRolloutStore,
        runs: &'a dyn AgentRunRegistry,
    ) -> Self {
        Self { boards, artifacts, reports, rollouts, runs }
    }

    /// Runs reconciliation.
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
        let presence = self.artifacts.presence(&project_id, card).await?;
        let report = self.reports.load(&project_id, card).await?;
        let review = CardReviewPlannerSnapshot::from_report(&report, presence.review_md);
        let rollout_record = self.rollouts.load(&project_id, card, None).await?;
        let homolog_gate = card.approved_gates().is_approved(HumanGate::HomologDeployValidate);
        let rollout = CardRolloutPlannerSnapshot::from_record(&rollout_record, homolog_gate);
        let release_md = self.rollouts.release_markdown_present(&project_id, card).await?;
        let rollout = rollout.with_release_markdown_on_disk(release_md);
        let active = self.runs.active_for_card(&project_id, &card_id).await?;
        let active_run = active.map(|snap| snap.status());
        let input = CardReconciliationInput::new(card, presence, active_run, review, rollout);
        let next_activity = CardReconciliationPlanner::plan(input);
        let pending_gate = match &next_activity {
            NextCardActivity::AwaitHumanGate { gate } => Some(*gate),
            _ => None,
        };
        let track = card.flow_track();
        Ok(ReconcileCardOutput {
            phase: card.phase(),
            active_phases: track.active_phases(),
            skipped_phases: track.skipped_phases(),
            has_spec: presence.spec_md,
            has_plan: presence.plan_md,
            has_tasks: presence.tasks_md,
            has_prompts: presence.prompts_dir,
            pending_gate,
            next_activity,
        })
    }
}
