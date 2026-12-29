//! [`CreateCardFromIssueHandler`].

use domain::{Card, CardIssue, ProjectId};

use super::search_issues::cards_by_issue;
use crate::board::ports::BoardRepository;
use crate::board::use_cases::create_card::{CreateCardHandler, CreateCardQuery};
use crate::issue::ports::{CardIssueRepository, IssueTracker};
use crate::issue::services::TrackerKeys;
use crate::shared::ports::PortError;

/// Turns an issue into a card.
#[derive(Debug, Clone)]
pub struct CreateCardFromIssueCommand {
    /// Project of the app.
    pub project_id: String,
    /// Number of the issue.
    pub number: u64,
    /// Who will have the card.
    pub owner_handle: Option<String>,
}

/// Creates a card with the title, the description, and the label of an issue, and ties them.
pub struct CreateCardFromIssueHandler<'a> {
    keys: TrackerKeys<'a>,
    tracker: &'a dyn IssueTracker,
    boards: &'a dyn BoardRepository,
    card_issues: &'a dyn CardIssueRepository,
    create: CreateCardHandler<'a>,
}

impl<'a> CreateCardFromIssueHandler<'a> {
    /// Creates the handler.
    #[must_use]
    pub const fn new(
        keys: TrackerKeys<'a>,
        tracker: &'a dyn IssueTracker,
        boards: &'a dyn BoardRepository,
        card_issues: &'a dyn CardIssueRepository,
        create: CreateCardHandler<'a>,
    ) -> Self {
        Self { keys, tracker, boards, card_issues, create }
    }

    /// Runs the use case.
    pub async fn handle(&self, command: CreateCardFromIssueCommand) -> Result<Card, PortError> {
        let project_id = ProjectId::new(command.project_id).map_err(PortError::rejected)?;
        let source = self.keys.source(&project_id).await?;
        let board = self.boards.load(&project_id).await?;
        let issues = self.card_issues.list(&project_id).await?;
        if let Some(card) = cards_by_issue(&board, &issues, &source.address).remove(&command.number)
        {
            let subject = card.title().to_owned();
            return Err(PortError::Refused { code: "issue.already_card", subject });
        }
        let access = self.keys.access(&source.address).await?;
        let issue = self.tracker.read(&access, command.number).await?;
        let text = issue.text();
        let card = self
            .create
            .handle(CreateCardQuery {
                project_id: project_id.as_str().to_owned(),
                title: text.title.clone(),
                description: Some(text.description.clone()),
                card_size: None,
                sprint_id: None,
                owner_handle: command.owner_handle,
                label_ids: source
                    .label_of(&issue.summary.kind)
                    .map(|own| own.as_str().to_owned())
                    .into_iter()
                    .collect(),
            })
            .await?
            .card;
        let own = CardIssue {
            address: source.address,
            number: command.number,
            used: Some(text),
            left_out: None,
        };
        if let Err(error) = self.card_issues.save(&project_id, card.id(), &own).await {
            // A card that does not know its issue would let the issue become another one.
            let mut edit = self.boards.edit(&project_id).await?;
            edit.board_mut().remove_card(card.id()).map_err(PortError::rejected)?;
            edit.save().await?;
            return Err(error);
        }
        Ok(card)
    }
}
