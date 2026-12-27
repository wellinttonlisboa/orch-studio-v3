use application::issue::use_cases::CardIssueView;
use domain::IssueChange;
use serde::{Deserialize, Serialize};
use specta::Type;

use super::issue_dto::{IssueCommentDto, IssueStateDto};
use super::issue_filters_dto::small;

/// What changed in an issue since its card took it.
#[derive(Debug, Clone, PartialEq, Serialize, Type)]
pub struct IssueChangeDto {
    /// Title before, when it is another one now.
    pub title_before: Option<String>,
    /// Description before, when it is another one now.
    pub description_before: Option<String>,
    /// Comments that were not there.
    pub new_comments: Vec<IssueCommentDto>,
}

/// The issue of a card, also when the tracker cannot be read.
#[derive(Debug, Clone, PartialEq, Serialize, Type)]
pub struct CardIssueDto {
    /// Number of the issue.
    pub number: u32,
    /// Page of the issue in the tracker.
    pub page: String,
    /// Title of now, or the last one known.
    pub title: Option<String>,
    /// Description of now, or the last one known.
    pub description: Option<String>,
    /// Where it stands. None when the tracker was not read.
    pub state: Option<IssueStateDto>,
    /// Code of why the tracker was not read.
    pub unread: Option<String>,
    /// Name that the message of that code mentions.
    pub unread_subject: Option<String>,
    /// What changed since the card took it.
    pub change: Option<IssueChangeDto>,
    /// Whether a person wrote in the card what the issue would replace.
    pub card_was_edited: bool,
}

/// Decides what a change of the issue does to its card.
#[derive(Debug, Clone, Copy, Deserialize, Type)]
pub struct DecideIssueChangeBody {
    /// Whether the card takes the text of now, or stays as it is.
    pub take: bool,
}

impl From<IssueChange> for IssueChangeDto {
    fn from(own: IssueChange) -> Self {
        Self {
            title_before: own.title_before,
            description_before: own.description_before,
            new_comments: own.new_comments.into_iter().map(Into::into).collect(),
        }
    }
}

impl From<CardIssueView> for CardIssueDto {
    fn from(own: CardIssueView) -> Self {
        let (title, description) = own.text.map(|own| (own.title, own.description)).unzip();
        let unread = own.unread.as_ref().map(|error| {
            let (code, subject) = error.message();
            (code.to_owned(), subject.to_owned())
        });
        let (unread, unread_subject) = unread.unzip();
        Self {
            number: small(own.number),
            page: own.page,
            title,
            description,
            state: own.state.map(Into::into),
            unread,
            unread_subject,
            change: own.change.map(Into::into),
            card_was_edited: own.card_was_edited,
        }
    }
}
