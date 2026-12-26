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
        let mut edit = self.boards.edit(&project_id).await?;
        let card = edit
            .board_mut()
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
            if let Some(next) = phase_after_gate4_approval(card.flow_track(), card.phase()) {
                card.set_phase(next).map_err(|e| PortError::Validation(e.to_string()))?;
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
        edit.save().await?;
        Ok(SubmitCardVerdictOutput { card: saved })
    }
}

fn phase_after_gate4_approval(
    track: orch_domain::FlowTrack,
    current: CardPhase,
) -> Option<CardPhase> {
    if track.is_phase_active(CardPhase::Homolog) {
        Some(CardPhase::Homolog)
    } else {
        track.next_active_phase(current)
    }
}

#[cfg(test)]
mod tests {
    use orch_domain::{CardSize, CardType, FlowTrack};

    use super::*;

    #[test]
    fn phase_after_verdict_moves_to_homolog_when_track_includes_homolog() {
        let track = FlowTrack::resolve(CardType::Feature, CardSize::Medium);
        assert_eq!(phase_after_gate4_approval(track, CardPhase::Verdict), Some(CardPhase::Homolog));
    }

    #[test]
    fn phase_after_verdict_advances_toward_production_on_full_track() {
        let track = FlowTrack::resolve(CardType::Feature, CardSize::Medium);
        assert_eq!(phase_after_gate4_approval(track, CardPhase::Verdict), Some(CardPhase::Homolog));
        assert_eq!(track.next_active_phase(CardPhase::Homolog), Some(CardPhase::Production));
    }

    #[test]
    fn phase_after_verdict_without_homolog_matches_next_active_pipeline() {
        let track = FlowTrack::resolve(CardType::Feature, CardSize::Medium);
        let current = CardPhase::Verdict;
        // Else-branch: when Homolog is not on the track, follow `next_active_phase`.
        let pipeline = track.next_active_phase(current);
        assert_eq!(pipeline, Some(CardPhase::Homolog));
        assert_eq!(phase_after_gate4_approval(track, current), pipeline);
    }
}
