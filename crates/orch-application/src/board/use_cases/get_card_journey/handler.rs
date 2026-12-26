//! [`GetCardJourneyHandler`].

use orch_domain::CardReconciliationInput;
use orch_domain::CardReconciliationPlanner;
use orch_domain::{
    CardId, CardJourneyStep, CardReviewPlannerSnapshot, CardRolloutPlannerSnapshot, HumanGate,
    NextCardActivity, ProjectId, project_card_journey_steps,
};

use super::output::GetCardJourneyOutput;
use super::query::GetCardJourneyQuery;
use crate::board::ports::{
    AgentRunRegistry, BoardRepository, CardArtifactStore, CardReviewReportStore, CardRolloutStore,
};
use crate::shared::ports::PortError;

pub struct GetCardJourneyHandler<'a> {
    boards: &'a dyn BoardRepository,
    artifacts: &'a dyn CardArtifactStore,
    reports: &'a dyn CardReviewReportStore,
    rollouts: &'a dyn CardRolloutStore,
    runs: &'a dyn AgentRunRegistry,
}

impl<'a> GetCardJourneyHandler<'a> {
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

    pub async fn handle(
        &self,
        query: GetCardJourneyQuery,
    ) -> Result<GetCardJourneyOutput, PortError> {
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
        let active = self.runs.active_for_card(&project_id, &card_id).await?;
        let presence_snapshot = presence;
        let input = CardReconciliationInput::new(
            card,
            presence_snapshot,
            active.map(|snap| snap.status()),
            review,
            rollout,
        );
        let next_activity = CardReconciliationPlanner::plan(input);
        let pending_gate = match &next_activity {
            NextCardActivity::AwaitHumanGate { gate } => Some(*gate),
            _ => None,
        };
        let steps = project_card_journey_steps(
            card,
            presence_snapshot,
            pending_gate,
            pending_gate.is_some(),
        );
        let current = CardJourneyStep::from_card_phase(card.phase());
        Ok(GetCardJourneyOutput {
            card: card.clone(),
            steps,
            current_step: current,
            pending_gate,
            next_activity,
        })
    }
}
