//! Submit the verdict of a card use case.

use crate::board::CardStageChange;
use crate::board::ports::{BoardRepository, CardReviewReportStore};
use crate::shared::ports::PortError;
use domain::{AutoFixLoopState, Card, CardId, CardStage, HumanGate, ProjectId, ReviewVerdict};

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
    change: CardStageChange<'a>,
}

impl<'a> SubmitCardVerdictHandler<'a> {
    #[must_use]
    pub const fn new(
        boards: &'a dyn BoardRepository,
        reports: &'a dyn CardReviewReportStore,
        change: CardStageChange<'a>,
    ) -> Self {
        Self { boards, reports, change }
    }

    pub async fn handle(
        &self,
        query: SubmitCardVerdictQuery,
    ) -> Result<SubmitCardVerdictOutput, PortError> {
        let project_id = ProjectId::new(query.project_id).map_err(PortError::rejected)?;
        let card_id = CardId::new(query.card_id).map_err(PortError::rejected)?;
        let verdict = ReviewVerdict::from_str_token(&query.verdict)
            .ok_or_else(|| PortError::invalid("request.invalid_value", query.verdict.clone()))?;
        if verdict == ReviewVerdict::Approved {
            let board = self.boards.load(&project_id).await?;
            let mut trial = board
                .card(&card_id)
                .cloned()
                .ok_or_else(|| PortError::missing("card.not_found", ""))?;
            // Hooks of a card that cannot be approved yet would run for nothing.
            if !self.reports.load(&project_id, &trial).await?.ready_for_verdict() {
                return Err(PortError::invalid("review.not_ready", ""));
            }
            let now = trial.stage();
            trial.approve_gate(HumanGate::Verdict);
            if trial.stage() != now {
                self.change.before(&project_id, &card_id, trial.stage()).await?;
            }
        }
        let mut edit = self.boards.edit(&project_id).await?;
        let card = edit
            .board_mut()
            .card_mut(&card_id)
            .ok_or_else(|| PortError::missing("card.not_found", ""))?;
        let from = card.stage();
        let mut report = self.reports.load(&project_id, card).await?;
        let notes = query.notes.unwrap_or_default();
        if verdict == ReviewVerdict::Approved && !report.ready_for_verdict() {
            return Err(PortError::invalid("review.not_ready", ""));
        }
        report = report.apply_verdict(verdict, notes);
        if verdict == ReviewVerdict::ChangesRequested {
            // What a person asks for begins another count of fixes.
            report = report.outdated().with_auto_fix(AutoFixLoopState::new());
        }
        self.reports.save(&project_id, card, &report).await?;

        if verdict == ReviewVerdict::Approved {
            card.approve_gate(HumanGate::Verdict);
        } else if verdict == ReviewVerdict::ChangesRequested {
            card.go_to(CardStage::Implement);
        }
        let saved = card.clone();
        edit.save().await?;
        self.change.after(&project_id, &saved, from).await;
        Ok(SubmitCardVerdictOutput { card: saved })
    }
}
