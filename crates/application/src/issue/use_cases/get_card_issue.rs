//! [`GetCardIssueHandler`].

use domain::{CardId, IssueChange, IssueState, IssueText, ProjectId};

use crate::board::ports::BoardRepository;
use crate::issue::ports::{CardIssueRepository, IssueTracker};
use crate::issue::services::TrackerKeys;
use crate::shared::ports::PortError;

/// Asks for the issue of a card.
#[derive(Debug, Clone)]
pub struct GetCardIssueQuery {
    /// Project of the app.
    pub project_id: String,
    /// The card.
    pub card_id: String,
}

/// The issue of a card, also when the tracker cannot be read.
#[derive(Debug)]
pub struct CardIssueView {
    /// Number of the issue.
    pub number: u64,
    /// Page of the issue in the tracker.
    pub page: String,
    /// The text of now, or the last one known.
    pub text: Option<IssueText>,
    /// Where it stands. None when the tracker was not read.
    pub state: Option<IssueState>,
    /// Why the tracker was not read.
    pub unread: Option<PortError>,
    /// What changed since the card took it.
    pub change: Option<IssueChange>,
    /// Whether a person changed the description of the card, which the issue would replace.
    pub card_was_edited: bool,
}

/// Reads the issue of a card and tells what changed in it.
pub struct GetCardIssueHandler<'a> {
    keys: TrackerKeys<'a>,
    tracker: &'a dyn IssueTracker,
    boards: &'a dyn BoardRepository,
    card_issues: &'a dyn CardIssueRepository,
}

impl<'a> GetCardIssueHandler<'a> {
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

    /// Runs the use case. None for a card that did not come from an issue.
    pub async fn handle(
        &self,
        query: GetCardIssueQuery,
    ) -> Result<Option<CardIssueView>, PortError> {
        let project_id = ProjectId::new(query.project_id).map_err(PortError::rejected)?;
        let card_id = CardId::new(query.card_id).map_err(PortError::rejected)?;
        let Some(mut own) = self.card_issues.find(&project_id, &card_id).await? else {
            return Ok(None);
        };
        let read = match self.keys.access(&own.address).await {
            Ok(access) => self.tracker.read(&access, own.number).await,
            Err(error) => Err(error),
        };
        let mut view = CardIssueView {
            number: own.number,
            page: own.address.issue_page(own.number),
            text: own.used.clone(),
            state: None,
            unread: None,
            change: None,
            card_was_edited: false,
        };
        let issue = match read {
            Ok(issue) => issue,
            Err(error) => return Ok(Some(CardIssueView { unread: Some(error), ..view })),
        };
        let now = issue.text();
        if own.used.is_none() {
            own.take(now.clone());
            self.card_issues.save(&project_id, &card_id, &own).await?;
        }
        view.change = own.change_to(&now);
        if let Some(used) = &own.used {
            let board = self.boards.load(&project_id).await?;
            view.card_was_edited = board.card(&card_id).is_some_and(|card| {
                card.description() != used.description || card.title() != used.title
            });
        }
        Ok(Some(CardIssueView { state: Some(issue.summary.state), text: Some(now), ..view }))
    }
}
