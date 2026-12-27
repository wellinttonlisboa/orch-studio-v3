//! [`CardIssue`].

use super::issue_text::{IssueChange, IssueText};
use super::tracker_address::TrackerAddress;

/// The issue that a card came from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CardIssue {
    /// Tracker of the issue.
    pub address: TrackerAddress,
    /// Number of the issue.
    pub number: u64,
    /// What the card took from it. Missing on a computer that never read the issue.
    pub used: Option<IssueText>,
    /// A later text that the person saw and left out of the card.
    pub left_out: Option<IssueText>,
}

impl CardIssue {
    /// What changed since the person last decided. The first text ever read is where it begins.
    #[must_use]
    pub fn change_to(&self, now: &IssueText) -> Option<IssueChange> {
        self.left_out.as_ref().or(self.used.as_ref()).and_then(|before| now.change_since(before))
    }

    /// The card takes the text of now.
    pub fn take(&mut self, now: IssueText) {
        self.used = Some(now);
        self.left_out = None;
    }

    /// The card stays as it is, and the text of now is not asked about again.
    pub fn leave_out(&mut self, now: IssueText) {
        self.left_out = Some(now);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::issue::IssueComment;

    fn text(description: &str, comments: &[(u64, &str)]) -> IssueText {
        let comments = comments.iter().map(|(id, text)| IssueComment {
            id: *id,
            author: "Ana".to_owned(),
            text: (*text).to_owned(),
            written_at_unix_ms: 0,
        });
        IssueText {
            title: "T".to_owned(),
            description: description.to_owned(),
            comments: comments.collect(),
        }
    }

    #[test]
    fn a_change_is_asked_about_once() {
        let mut own = CardIssue {
            address: TrackerAddress::new("https://a.com").expect("address"),
            number: 1,
            used: None,
            left_out: None,
        };
        let first = text("one", &[(1, "x")]);
        assert_eq!(own.change_to(&first), None);
        own.take(first.clone());
        assert_eq!(own.change_to(&first), None);

        let second = text("two", &[(1, "x"), (2, "y")]);
        let change = own.change_to(&second).expect("change");
        assert_eq!(change.description_before.as_deref(), Some("one"));
        assert_eq!((change.title_before, change.new_comments.len()), (None, 1));
        own.leave_out(second.clone());
        assert_eq!(own.change_to(&second), None);
        assert_eq!(own.used, Some(first));

        let third = text("three", &[(1, "x"), (2, "y")]);
        let change = own.change_to(&third).expect("change");
        assert_eq!(change.description_before.as_deref(), Some("two"));
        own.take(third.clone());
        assert_eq!((own.used, own.left_out), (Some(third), None));
    }
}
