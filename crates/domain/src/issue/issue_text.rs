//! [`IssueText`].

use super::whole_issue::IssueComment;

/// Words of an issue that a card takes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IssueText {
    /// Title.
    pub title: String,
    /// Description.
    pub description: String,
    /// Comments, first written first.
    pub comments: Vec<IssueComment>,
}

/// What changed in an issue since a person last looked at it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IssueChange {
    /// Title before, when it is another one now.
    pub title_before: Option<String>,
    /// Description before, when it is another one now.
    pub description_before: Option<String>,
    /// Comments that were not there, or that are written in another way.
    pub new_comments: Vec<IssueComment>,
}

impl IssueText {
    /// What is different here from `before`. None when nothing a card takes changed.
    #[must_use]
    pub fn change_since(&self, before: &Self) -> Option<IssueChange> {
        let other = |now: &str, then: &str| (now != then).then(|| then.to_owned());
        let is_new = |own: &&IssueComment| {
            !before.comments.iter().any(|old| old.id == own.id && old.text == own.text)
        };
        let change = IssueChange {
            title_before: other(&self.title, &before.title),
            description_before: other(&self.description, &before.description),
            new_comments: self.comments.iter().filter(is_new).cloned().collect(),
        };
        let nothing = change.title_before.is_none()
            && change.description_before.is_none()
            && change.new_comments.is_empty();
        (!nothing).then_some(change)
    }
}
