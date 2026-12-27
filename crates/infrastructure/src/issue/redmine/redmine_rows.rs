//! What the API of Redmine answers.

use chrono::DateTime;
use domain::{
    Issue, IssueAttachment, IssueComment, IssueOption, IssueState, IssueSummary, TrackedProject,
};
use serde::Deserialize;

use crate::issue::plain_text::plain_text;

/// Something with an id and a name.
#[derive(Debug, Deserialize)]
pub(super) struct Named {
    pub(super) id: u64,
    #[serde(default)]
    pub(super) name: String,
}

impl From<Named> for IssueOption {
    fn from(own: Named) -> Self {
        Self { id: own.id, name: own.name }
    }
}

#[derive(Debug, Deserialize)]
pub(super) struct UserPage {
    pub(super) user: User,
}

#[derive(Debug, Deserialize)]
pub(super) struct User {
    #[serde(default)]
    pub(super) firstname: String,
    #[serde(default)]
    pub(super) lastname: String,
    #[serde(default)]
    pub(super) login: String,
}

#[derive(Debug, Default, Deserialize)]
pub(super) struct ProjectsPage {
    pub(super) projects: Vec<Project>,
    #[serde(default)]
    pub(super) total_count: u64,
}

#[derive(Debug, Deserialize)]
pub(super) struct Project {
    pub(super) id: u64,
    pub(super) name: String,
    /// 1 for one in use. Old servers do not say.
    pub(super) status: Option<u8>,
}

impl Project {
    pub(super) fn in_use(self) -> Option<TrackedProject> {
        let in_use = self.status.is_none_or(|own| own == 1);
        in_use.then_some(TrackedProject { id: self.id, name: self.name })
    }
}

#[derive(Debug, Deserialize)]
pub(super) struct ProjectPage {
    pub(super) project: ProjectWithTrackers,
}

#[derive(Debug, Deserialize)]
pub(super) struct ProjectWithTrackers {
    #[serde(default)]
    pub(super) trackers: Vec<Named>,
}

#[derive(Debug, Default, Deserialize)]
pub(super) struct StatusesPage {
    pub(super) issue_statuses: Vec<Named>,
}

#[derive(Debug, Default, Deserialize)]
pub(super) struct VersionsPage {
    pub(super) versions: Vec<Version>,
}

#[derive(Debug, Deserialize)]
pub(super) struct Version {
    #[serde(flatten)]
    pub(super) named: Named,
    #[serde(default)]
    pub(super) status: String,
}

#[derive(Debug, Default, Deserialize)]
pub(super) struct MembersPage {
    pub(super) memberships: Vec<Member>,
}

#[derive(Debug, Deserialize)]
pub(super) struct Member {
    /// None for a group.
    pub(super) user: Option<Named>,
}

#[derive(Debug, Deserialize)]
pub(super) struct IssuesPage {
    pub(super) issues: Vec<Row>,
    #[serde(default)]
    pub(super) total_count: u64,
}

#[derive(Debug, Deserialize)]
pub(super) struct IssuePage {
    pub(super) issue: Row,
}

#[derive(Debug, Deserialize)]
pub(super) struct Status {
    #[serde(default)]
    name: String,
    #[serde(default)]
    is_closed: bool,
}

/// An issue. The list leaves out the last two.
#[derive(Debug, Deserialize)]
pub(super) struct Row {
    id: u64,
    #[serde(default)]
    subject: String,
    tracker: Option<Named>,
    status: Option<Status>,
    priority: Option<Named>,
    author: Option<Named>,
    assigned_to: Option<Named>,
    fixed_version: Option<Named>,
    description: Option<String>,
    due_date: Option<String>,
    created_on: Option<String>,
    closed_on: Option<String>,
    #[serde(default)]
    attachments: Vec<Attachment>,
    #[serde(default)]
    journals: Vec<Journal>,
}

#[derive(Debug, Deserialize)]
struct Attachment {
    filename: String,
    #[serde(default)]
    filesize: u64,
}

/// A change of an issue. Only the ones with notes are comments.
#[derive(Debug, Deserialize)]
struct Journal {
    id: u64,
    user: Option<Named>,
    notes: Option<String>,
    created_on: Option<String>,
    #[serde(default)]
    private_notes: bool,
}

fn moment(text: Option<&str>) -> i64 {
    let read = text.and_then(|own| DateTime::parse_from_rfc3339(own).ok());
    read.map(|own| own.timestamp_millis()).unwrap_or_default()
}

fn name(own: Option<Named>) -> Option<String> {
    own.map(|own| own.name).filter(|own| !own.is_empty())
}

impl Row {
    pub(super) fn summary(self) -> IssueSummary {
        self.whole().summary
    }

    pub(super) fn whole(self) -> Issue {
        let state = self.status.map(|own| IssueState {
            name: own.name,
            // Old servers only tell when it was closed.
            closed: own.is_closed || self.closed_on.is_some_and(|own| !own.is_empty()),
        });
        // What somebody wrote only for some people does not go to a card, nor to an agent.
        let comments = self.journals.into_iter().filter(|own| !own.private_notes);
        let comments = comments.filter_map(|own| {
            let text = plain_text(&own.notes?);
            (!text.is_empty()).then(|| IssueComment {
                id: own.id,
                author: name(own.user).unwrap_or_default(),
                text,
                written_at_unix_ms: moment(own.created_on.as_deref()),
            })
        });
        let attachments = self.attachments.into_iter();
        Issue {
            summary: IssueSummary {
                number: self.id,
                title: if self.subject.trim().is_empty() {
                    format!("#{}", self.id)
                } else {
                    self.subject.trim().to_owned()
                },
                kind: name(self.tracker).unwrap_or_default(),
                state: state.unwrap_or(IssueState { name: String::new(), closed: false }),
                assignee: name(self.assigned_to),
            },
            description: plain_text(self.description.as_deref().unwrap_or_default()),
            priority: name(self.priority),
            version: name(self.fixed_version),
            due_date: self.due_date.filter(|own| !own.is_empty()),
            author: name(self.author).unwrap_or_default(),
            opened_at_unix_ms: moment(self.created_on.as_deref()),
            attachments: attachments
                .map(|own| IssueAttachment { name: own.filename, bytes: own.filesize })
                .collect(),
            comments: comments.collect(),
        }
    }
}
