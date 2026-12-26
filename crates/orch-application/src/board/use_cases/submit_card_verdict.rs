//! Submit Gate 4 verdict use case.

use crate::board::ports::{BoardRepository, CardReviewReportStore};
use crate::shared::ports::PortError;
use orch_domain::{Card, CardId, CardStage, HumanGate, ProjectId, ReviewVerdict};

pub struct SubmitCardVerdictQuery {
    pub project_id: String,
    pub card_id: String,
    pub verdict: String,
    pub notes: Option<String>,
}

pub struct SubmitCardVerdictOutput {
    pub card: Card,
}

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
        } else if verdict == ReviewVerdict::ChangesRequested {
            card.go_to(CardStage::Implement).map_err(|e| PortError::Validation(e.to_string()))?;
        }
        let saved = card.clone();
        edit.save().await?;
        Ok(SubmitCardVerdictOutput { card: saved })
    }
}
