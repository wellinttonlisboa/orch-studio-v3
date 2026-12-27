//! [`ReadIssueHandler`].

use domain::{Card, Issue, ProjectId};

use super::search_issues::cards_by_issue;
use crate::board::ports::BoardRepository;
use crate::issue::ports::{CardIssueRepository, IssueTracker};
use crate::issue::services::TrackerKeys;
use crate::shared::ports::PortError;

/// Opens an issue.
#[derive(Debug, Clone)]
pub struct ReadIssueQuery {
    /// Project of the app.
    pub project_id: String,
    /// Number of the issue.
    pub number: u64,
}

/// A whole issue and its card.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IssueView {
    /// The issue.
    pub issue: Issue,
    /// Page of the issue in the tracker.
    pub page: String,
    /// Its card, while it is on the board.
    pub card: Option<Card>,
}

/// Reads an issue of the tracker of a project.
pub struct ReadIssueHandler<'a> {
    keys: TrackerKeys<'a>,
    tracker: &'a dyn IssueTracker,
    boards: &'a dyn BoardRepository,
    card_issues: &'a dyn CardIssueRepository,
}

impl<'a> ReadIssueHandler<'a> {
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
    pub async fn handle(&self, query: ReadIssueQuery) -> Result<IssueView, PortError> {
        let project_id = ProjectId::new(query.project_id).map_err(PortError::rejected)?;
        let address = self.keys.source(&project_id).await?.address;
        let issue = self.tracker.read(&self.keys.access(&address).await?, query.number).await?;
        let board = self.boards.load(&project_id).await?;
        let issues = self.card_issues.list(&project_id).await?;
        let card = cards_by_issue(&board, &issues, &address).remove(&query.number);
        Ok(IssueView { page: address.issue_page(query.number), issue, card })
    }
}
