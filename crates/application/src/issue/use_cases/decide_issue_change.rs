//! [`DecideIssueChangeHandler`].

use domain::{CardId, ProjectId};

use crate::board::ports::BoardRepository;
use crate::issue::ports::{CardIssueRepository, IssueTracker};
use crate::issue::services::TrackerKeys;
use crate::shared::ports::PortError;

/// Decides what a change of the issue does to its card.
#[derive(Debug, Clone)]
pub struct DecideIssueChangeCommand {
    /// Project of the app.
    pub project_id: String,
    /// The card.
    pub card_id: String,
    /// Whether the card takes the text of now, or stays as it is.
    pub take: bool,
}

/// Brings the text of the issue to the card, or leaves it out.
pub struct DecideIssueChangeHandler<'a> {
    keys: TrackerKeys<'a>,
    tracker: &'a dyn IssueTracker,
    boards: &'a dyn BoardRepository,
    card_issues: &'a dyn CardIssueRepository,
}

impl<'a> DecideIssueChangeHandler<'a> {
    /// Creates the handler.
    #[must_use]
    pub const fn new(
        keys: TrackerKeys<'a>,
        tracker: &'a dyn IssueTracker,
        boards: &'a dyn BoardRepository,
        card_issues: &'a dyn CardIssueRepository,
    ) -> Self {
        Self { keys, tracker, boards, card_issues }
    }

    /// Runs the use case.
    pub async fn handle(&self, command: DecideIssueChangeCommand) -> Result<(), PortError> {
        let project_id = ProjectId::new(command.project_id).map_err(PortError::rejected)?;
        let card_id = CardId::new(command.card_id).map_err(PortError::rejected)?;
        let own = self.card_issues.find(&project_id, &card_id).await?;
        let mut own = own.ok_or_else(|| PortError::missing("issue.not_found", ""))?;
        let access = self.keys.access(&own.address).await?;
        let now = self.tracker.read(&access, own.number).await?.text();
        if command.take {
            let mut edit = self.boards.edit(&project_id).await?;
            let card = edit
                .board_mut()
                .card_mut(&card_id)
                .ok_or_else(|| PortError::missing("card.not_found", ""))?;
            card.rename(now.title.clone()).map_err(PortError::rejected)?;
            card.set_description(now.description.clone());
            edit.save().await?;
            own.take(now);
        } else {
            own.leave_out(now);
        }
        self.card_issues.save(&project_id, &card_id, &own).await
    }
}
