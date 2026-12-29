//! [`DismissReviewFindingHandler`].

use crate::board::ports::{BoardRepository, CardReviewReportStore};
use crate::shared::ports::PortError;
use domain::{CardId, ProjectId};

/// Leaves a finding out of the verdict, or brings it back.
#[derive(Debug, Clone)]
pub struct DismissReviewFindingCommand {
    /// Project id.
    pub project_id: String,
    /// Card id.
    pub card_id: String,
    /// Id of the finding.
    pub finding_id: String,
    /// Why. None brings the finding back.
    pub reason: Option<String>,
}

/// A person decides that a finding is not a problem, and says why.
pub struct DismissReviewFindingHandler<'a> {
    boards: &'a dyn BoardRepository,
    reports: &'a dyn CardReviewReportStore,
}

impl<'a> DismissReviewFindingHandler<'a> {
    /// Creates the handler.
    #[must_use]
    pub const fn new(
        boards: &'a dyn BoardRepository,
        reports: &'a dyn CardReviewReportStore,
    ) -> Self {
        Self { boards, reports }
    }

    /// Runs the use case.
    pub async fn handle(&self, command: DismissReviewFindingCommand) -> Result<(), PortError> {
        let reason = command.reason.map(|own| own.trim().to_owned());
        if reason.as_ref().is_some_and(String::is_empty) {
            return Err(PortError::invalid("review.dismissal_without_reason", ""));
        }
        let project_id = ProjectId::new(command.project_id).map_err(PortError::rejected)?;
        let card_id = CardId::new(command.card_id).map_err(PortError::rejected)?;
        // Held while the report changes, as the other changes of a review do.
        let mut edit = self.boards.edit(&project_id).await?;
        let missing = || PortError::missing("card.not_found", "");
        let card = edit.board_mut().card(&card_id).ok_or_else(missing)?;
        let report = self.reports.load(&project_id, card).await?;
        let mut findings = report.findings().to_vec();
        let finding = findings.iter_mut().find(|own| own.id() == command.finding_id);
        let finding = finding.ok_or_else(|| PortError::missing("review.finding_not_found", ""))?;
        *finding = finding.clone().with_dismissal(reason);
        self.reports.save(&project_id, card, &report.with_findings(findings)).await
    }
}
