//! Generate release artifacts and close the card.

use crate::board::CardStageChange;
use crate::board::ports::{BoardRepository, CardRolloutStore};
use crate::flow::use_cases::evaluate_card_gates::{
    EvaluateCardGatesHandler, EvaluateCardGatesQuery,
};
use crate::shared::ports::PortError;
use domain::{Card, CardId, CardRolloutRecord, CardType, FlowGate, ProjectId};

/// Completes production release and closes the card.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CompleteCardReleaseQuery {
    /// Owning project id.
    pub project_id: String,
    /// Card id.
    pub card_id: String,
    /// Optional hotfix postmortem summary body.
    pub postmortem_summary: Option<String>,
}

/// Card marked done after release artifacts are written.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CompleteCardReleaseOutput {
    /// Updated card in `done` status.
    pub card: Card,
    /// Saved rollout aggregate.
    pub record: CardRolloutRecord,
}

/// Code of a delivery refused because the card did not reach production.
const NOT_IN_PRODUCTION: &str = "card.not_in_production";
/// Code of a delivery refused because there is no production deployment yet.
const NOT_DEPLOYED: &str = "card.production_not_deployed";
/// Code of a delivery refused because something on the card is still open.
const COMPLETION_BLOCKED: &str = "card.completion_blocked";

/// Closes the release of a card, the only way to deliver it.
pub struct CompleteCardReleaseHandler<'a> {
    boards: &'a dyn BoardRepository,
    rollouts: &'a dyn CardRolloutStore,
    gates: EvaluateCardGatesHandler<'a>,
    change: CardStageChange<'a>,
}

impl<'a> CompleteCardReleaseHandler<'a> {
    #[must_use]
    pub const fn new(
        boards: &'a dyn BoardRepository,
        rollouts: &'a dyn CardRolloutStore,
        gates: EvaluateCardGatesHandler<'a>,
        change: CardStageChange<'a>,
    ) -> Self {
        Self { boards, rollouts, gates, change }
    }

    pub async fn handle(
        &self,
        query: CompleteCardReleaseQuery,
    ) -> Result<CompleteCardReleaseOutput, PortError> {
        let project_id = ProjectId::new(query.project_id).map_err(PortError::rejected)?;
        let card_id = CardId::new(query.card_id).map_err(PortError::rejected)?;
        let mut edit = self.boards.edit(&project_id).await?;
        let card = edit
            .board_mut()
            .card_mut(&card_id)
            .ok_or_else(|| PortError::missing("card.not_found", ""))?;
        let mut record = self.rollouts.load(&project_id, card, None).await?;
        if !record.production_release_ready() {
            let subject = card.title().to_owned();
            return Err(PortError::Refused { code: NOT_DEPLOYED, subject });
        }
        let from = card.stage();
        if card.deliver().is_err() {
            let subject = card.title().to_owned();
            return Err(PortError::Refused { code: NOT_IN_PRODUCTION, subject });
        }
        let checks = EvaluateCardGatesQuery {
            project_id: project_id.as_str().to_owned(),
            card_id: card_id.as_str().to_owned(),
            gate: FlowGate::CompleteCard.as_str().to_owned(),
        };
        if !self.gates.handle(checks).await?.evaluation.allowed() {
            let subject = card.title().to_owned();
            return Err(PortError::Refused { code: COMPLETION_BLOCKED, subject });
        }
        let needs_postmortem = card.card_type() == CardType::Hotfix;
        let summary = query.postmortem_summary.unwrap_or_else(|| {
            "Hotfix released to production. Capture incident timeline and prevention actions."
                .to_owned()
        });
        record.mark_release_generated(needs_postmortem);
        record.mark_production_verified();
        let postmortem_ref = if needs_postmortem { Some(summary.as_str()) } else { None };
        self.rollouts.write_release_artifacts(&project_id, card, &record, postmortem_ref).await?;
        self.rollouts.save(&project_id, card, &record).await?;
        let saved = card.clone();
        edit.save().await?;
        self.change.after(&project_id, &saved, from).await;
        Ok(CompleteCardReleaseOutput { card: saved, record })
    }
}
