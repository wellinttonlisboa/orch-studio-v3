//! [`SearchIssuesHandler`].

use std::collections::HashMap;

use domain::{Board, Card, CardIssue, IssueSearch, IssueSummary, ProjectId, TrackerAddress};

use crate::board::ports::BoardRepository;
use crate::issue::ports::{CardIssueRepository, IssueTracker};
use crate::issue::services::TrackerKeys;
use crate::shared::ports::PortError;

/// Looks for issues of a project.
#[derive(Debug, Clone)]
pub struct SearchIssuesQuery {
    /// Project of the app.
    pub project_id: String,
    /// Which ones.
    pub search: IssueSearch,
}

/// An issue and the card that came from it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FoundIssue {
    /// The issue.
    pub issue: IssueSummary,
    /// Its card, while it is on the board.
    pub card: Option<Card>,
}

/// Part of a list.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SearchIssuesOutput {
    /// The ones changed last come first.
    pub issues: Vec<FoundIssue>,
    /// How many there are in all pages.
    pub total: u64,
    /// How many fit in a page.
    pub page_size: u32,
}

/// Lists the issues of a project with their cards.
pub struct SearchIssuesHandler<'a> {
    keys: TrackerKeys<'a>,
    tracker: &'a dyn IssueTracker,
    boards: &'a dyn BoardRepository,
    card_issues: &'a dyn CardIssueRepository,
}

impl<'a> SearchIssuesHandler<'a> {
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
    pub async fn handle(&self, query: SearchIssuesQuery) -> Result<SearchIssuesOutput, PortError> {
        let project_id = ProjectId::new(query.project_id).map_err(PortError::rejected)?;
        let (access, source, project) = self.keys.project(&project_id).await?;
        let page = self.tracker.search(&access, project.id, &query.search).await?;
        let board = self.boards.load(&project_id).await?;
        let mut cards =
            cards_by_issue(&board, &self.card_issues.list(&project_id).await?, &source.address);
        let with_card = |issue: IssueSummary| {
            let card = cards.remove(&issue.number);
            FoundIssue { issue, card }
        };
        Ok(SearchIssuesOutput {
            issues: page.issues.into_iter().map(with_card).collect(),
            total: page.total,
            page_size: page.page_size,
        })
    }
}

/// Cards of the board by the number of their issue in a tracker.
pub(super) fn cards_by_issue(
    board: &Board,
    issues: &[(domain::CardId, CardIssue)],
    address: &TrackerAddress,
) -> HashMap<u64, Card> {
    let own = issues.iter().filter(|(_, issue)| issue.address == *address);
    own.filter_map(|(id, issue)| Some((issue.number, board.card(id)?.clone()))).collect()
}
