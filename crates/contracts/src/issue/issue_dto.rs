use application::issue::use_cases::{FoundIssue, IssueView, SearchIssuesOutput};
use domain::{Card, IssueComment, IssueState};
use serde::{Deserialize, Serialize};
use specta::Type;

use super::issue_filters_dto::small;

/// Where an issue stands, in the words of the tracker.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
pub struct IssueStateDto {
    /// Its name there.
    pub name: String,
    /// Whether nobody works on it anymore.
    pub closed: bool,
}

/// The card that came from an issue.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
pub struct IssueCardDto {
    /// Id of the card.
    pub id: String,
    /// Where the card stands.
    pub stage: String,
}

/// An issue in a list.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
pub struct IssueSummaryDto {
    /// Number that people call it by.
    pub number: u32,
    /// Title.
    pub title: String,
    /// Name of its type.
    pub kind: String,
    /// Where it stands.
    pub state: IssueStateDto,
    /// Who has it.
    pub assignee: Option<String>,
    /// Its card, while it is on the board.
    pub card: Option<IssueCardDto>,
}

/// Part of a list of issues.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
pub struct IssuePageDto {
    /// The ones changed last come first.
    pub issues: Vec<IssueSummaryDto>,
    /// How many there are in all pages.
    pub total: u32,
    /// How many fit in a page.
    pub page_size: u32,
}

/// What a person wrote in an issue.
#[derive(Debug, Clone, PartialEq, Serialize, Type)]
pub struct IssueCommentDto {
    /// Number of the comment.
    pub id: u32,
    /// Who wrote it.
    pub author: String,
    /// The text.
    pub text: String,
    /// When.
    pub written_at_unix_ms: f64,
}

/// File of an issue.
#[derive(Debug, Clone, PartialEq, Serialize, Type)]
pub struct IssueAttachmentDto {
    /// Name of the file.
    pub name: String,
    /// Its size.
    pub bytes: f64,
}

/// A whole issue.
#[derive(Debug, Clone, PartialEq, Serialize, Type)]
pub struct IssueDto {
    /// What the list shows.
    pub summary: IssueSummaryDto,
    /// Page of the issue in the tracker.
    pub page: String,
    /// Description.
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
    pub opened_at_unix_ms: f64,
    /// Files.
    pub attachments: Vec<IssueAttachmentDto>,
    /// What people wrote, first written first.
    pub comments: Vec<IssueCommentDto>,
}

/// Turns an issue into a card.
#[derive(Debug, Clone, Deserialize, Type)]
pub struct CreateCardFromIssueBody {
    /// Who will have the card.
    pub owner_handle: Option<String>,
}

impl From<IssueState> for IssueStateDto {
    fn from(own: IssueState) -> Self {
        Self { name: own.name, closed: own.closed }
    }
}

impl From<&Card> for IssueCardDto {
    fn from(own: &Card) -> Self {
        Self { id: own.id().as_str().to_owned(), stage: own.stage().as_str().to_owned() }
    }
}

impl From<FoundIssue> for IssueSummaryDto {
    fn from(FoundIssue { issue, card }: FoundIssue) -> Self {
        Self {
            number: small(issue.number),
            title: issue.title,
            kind: issue.kind,
            state: issue.state.into(),
            assignee: issue.assignee,
            card: card.as_ref().map(Into::into),
        }
    }
}

impl From<SearchIssuesOutput> for IssuePageDto {
    fn from(own: SearchIssuesOutput) -> Self {
        Self {
            issues: own.issues.into_iter().map(Into::into).collect(),
            total: small(own.total),
            page_size: own.page_size,
        }
    }
}

impl From<IssueComment> for IssueCommentDto {
    #[allow(clippy::cast_precision_loss)]
    fn from(own: IssueComment) -> Self {
        Self {
            id: small(own.id),
            author: own.author,
            text: own.text,
            written_at_unix_ms: own.written_at_unix_ms as f64,
        }
    }
}

impl From<IssueView> for IssueDto {
    #[allow(clippy::cast_precision_loss)]
    fn from(IssueView { issue, page, card }: IssueView) -> Self {
        let attachments = issue.attachments.into_iter();
        Self {
            summary: FoundIssue { issue: issue.summary, card }.into(),
            page,
            description: issue.description,
            priority: issue.priority,
            version: issue.version,
            due_date: issue.due_date,
            author: issue.author,
            opened_at_unix_ms: issue.opened_at_unix_ms as f64,
            attachments: attachments
                .map(|own| IssueAttachmentDto { name: own.name, bytes: own.bytes as f64 })
                .collect(),
            comments: issue.comments.into_iter().map(Into::into).collect(),
        }
    }
}
