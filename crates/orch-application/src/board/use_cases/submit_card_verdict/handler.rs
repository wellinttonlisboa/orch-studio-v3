//! [`SubmitCardVerdictHandler`].

use orch_domain::{CardId, CardPhase, CardStatus, HumanGate, ProjectId, ReviewVerdict};

use super::output::SubmitCardVerdictOutput;
use super::query::SubmitCardVerdictQuery;
use crate::board::ports::{BoardRepository, CardReviewReportStore};
use crate::shared::ports::PortError;

pub struct SubmitCardVerdictHandler<'a> {
    boards: &'a dyn BoardRepository,
    reports: &'a dyn CardReviewReportStore,
}

impl<'a> SubmitCardVerdictHandler<'a> {
    #[must_use]
    pub const fn new(
        boards: &'a dyn BoardRepository,
        reports: &'a dyn CardReviewReportStore,
    ) -> Self {
        Self { boards, reports }
    }

    pub async fn handle(
        &self,
        query: SubmitCardVerdictQuery,
    ) -> Result<SubmitCardVerdictOutput, PortError> {
        let project_id =
            ProjectId::new(query.project_id).map_err(|e| PortError::Validation(e.to_string()))?;
        let card_id =
            CardId::new(query.card_id).map_err(|e| PortError::Validation(e.to_string()))?;
        let verdict = ReviewVerdict::from_str_token(&query.verdict).ok_or_else(|| {
            PortError::Validation(format!("invalid review verdict: {}", query.verdict))
        })?;
        let mut board = self.boards.load(&project_id).await?;
        let card = board
            .card_mut(&card_id)
            .ok_or_else(|| PortError::Validation("card not found".to_owned()))?;
        let mut report = self.reports.load(&project_id, card).await?;
        let notes = query.notes.unwrap_or_default();
        if verdict == ReviewVerdict::Approved && !report.gate4_ready() {
            return Err(PortError::Validation(
                "cannot approve Gate 4 while blockers, majors, or missing checks remain".to_owned(),
            ));
        }
        report = report.apply_verdict(verdict, notes);
        self.reports.save(&project_id, card, &report).await?;

        if verdict == ReviewVerdict::Approved {
            card.approve_gate(HumanGate::Verdict);
            if card.flow_track().is_phase_active(CardPhase::Homolog) {
                card.set_phase(CardPhase::Homolog)
                    .map_err(|e| PortError::Validation(e.to_string()))?;
            }
        } else if verdict == ReviewVerdict::ChangesRequested {
            card.set_phase(CardPhase::Implement)
                .map_err(|e| PortError::Validation(e.to_string()))?;
        }
        if card.status() != CardStatus::WithAgent {
            card.transition_to(CardStatus::WithYou)
                .map_err(|e| PortError::Validation(e.to_string()))?;
        }
        let saved = card.clone();
        self.boards.save(&board).await?;
        Ok(SubmitCardVerdictOutput { card: saved })
    }
}
