//! [`Issue`].

use super::issue_text::IssueText;

/// Where an issue stands in the tracker, in the words of the tracker.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IssueState {
    /// Its name there.
    pub name: String,
    /// Whether nobody works on it anymore.
    pub closed: bool,
}

/// An issue in a list.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IssueSummary {
    /// Number that people call it by.
    pub number: u64,
    /// Title.
    pub title: String,
    /// Name of its type, as the tracker calls it.
    pub kind: String,
    /// Where it stands.
    pub state: IssueState,
    /// Who has it.
    pub assignee: Option<String>,
}

/// What a person wrote in an issue.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IssueComment {
    /// Number of the comment in the tracker.
    pub id: u64,
    /// Who wrote it.
    pub author: String,
    /// The text.
    pub text: String,
    /// When.
    pub written_at_unix_ms: i64,
}

/// File of an issue. The app only tells that it is there.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IssueAttachment {
    /// Name of the file.
    pub name: String,
    /// Its size.
    pub bytes: u64,
}

/// A whole issue.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Issue {
    /// What the list shows.
    pub summary: IssueSummary,
    /// Text of the description, without marks of a page.
    pub description: String,
    /// Name of the priority.
    pub priority: Option<String>,
    /// Name of the version.
    pub version: Option<String>,
    /// Day it is due, as `2027-01-09`.
    pub due_date: Option<String>,
    /// Who opened it.
    pub author: String,
    /// When it was opened.
    pub opened_at_unix_ms: i64,
    /// Files.
    pub attachments: Vec<IssueAttachment>,
    /// What people wrote, first written first.
    pub comments: Vec<IssueComment>,
}

impl Issue {
    /// What matters to a card.
    #[must_use]
    pub fn text(&self) -> IssueText {
        IssueText {
            title: self.summary.title.clone(),
            description: self.description.clone(),
            comments: self.comments.clone(),
        }
    }
}
