//! What the pages of the REST API have.

use chrono::DateTime;
use domain::{
    FileDiff, HostPerson, MergeRequestActivity, MergeRequestCommit, ReviewNote, ReviewThread,
    ThreadPlace,
};
use serde::Deserialize;

/// Zero for a moment that nobody can read.
pub(super) fn moment(raw: &str) -> i64 {
    DateTime::parse_from_rfc3339(raw).map_or(0, |own| own.timestamp_millis())
}

#[derive(Debug, Deserialize)]
pub(super) struct User {
    #[serde(default)]
    name: String,
    username: String,
}

impl From<User> for HostPerson {
    fn from(own: User) -> Self {
        Self { name: own.name, username: own.username }
    }
}

/// Only the number of a merge request.
#[derive(Debug, Deserialize)]
pub(super) struct Numbered {
    pub(super) iid: u64,
}

#[derive(Debug, Deserialize)]
pub(super) struct Commit {
    short_id: String,
    title: String,
    #[serde(default)]
    author_name: String,
}

impl From<Commit> for MergeRequestCommit {
    fn from(own: Commit) -> Self {
        Self { short_id: own.short_id, title: own.title, author: own.author_name }
    }
}

/// The page of the changes that servers before 15.7 have.
#[derive(Debug, Deserialize)]
pub(super) struct Changes {
    pub(super) changes: Vec<Diff>,
}

#[derive(Debug, Deserialize)]
pub(super) struct Diff {
    old_path: String,
    new_path: String,
    #[serde(default, rename = "diff")]
    lines: String,
    #[serde(default)]
    collapsed: Option<bool>,
    #[serde(default)]
    too_large: Option<bool>,
}

impl From<Diff> for FileDiff {
    fn from(own: Diff) -> Self {
        let moved = own.old_path != own.new_path;
        Self {
            path: own.new_path,
            previous_path: moved.then_some(own.old_path),
            hunks: Self::read_hunks(&own.lines),
            left_out: own.collapsed == Some(true) || own.too_large == Some(true),
        }
    }
}

#[derive(Debug, Deserialize)]
struct Author {
    #[serde(default)]
    name: String,
}

#[derive(Debug, Deserialize)]
struct Position {
    new_path: Option<String>,
    old_path: Option<String>,
    new_line: Option<u32>,
    old_line: Option<u32>,
}

#[derive(Debug, Deserialize)]
struct Note {
    #[serde(default)]
    body: String,
    author: Option<Author>,
    #[serde(default)]
    created_at: String,
    #[serde(default)]
    system: bool,
    #[serde(default)]
    resolvable: bool,
    #[serde(default)]
    resolved: Option<bool>,
    position: Option<Position>,
}

impl Note {
    fn writer(&self) -> String {
        self.author.as_ref().map(|own| own.name.clone()).unwrap_or_default()
    }
}

#[derive(Debug, Deserialize)]
pub(super) struct Discussion {
    id: String,
    notes: Vec<Note>,
}

/// A conversation of people, or something that the server wrote.
pub(super) enum Written {
    Thread(ReviewThread),
    Activity(Vec<MergeRequestActivity>),
}

impl Discussion {
    pub(super) fn sort(self) -> Written {
        if self.notes.iter().all(|own| own.system) {
            let notes = self.notes.into_iter().map(|own| MergeRequestActivity {
                author: own.writer(),
                at_unix_ms: moment(&own.created_at),
                text: own.body,
            });
            return Written::Activity(notes.collect());
        }
        let solved: Vec<_> =
            self.notes.iter().filter(|own| own.resolvable).map(|own| own.resolved).collect();
        let place = self.notes.first().and_then(|own| own.position.as_ref()).and_then(|own| {
            let path = own.new_path.clone().or_else(|| own.old_path.clone())?;
            Some(ThreadPlace { path, old_line: own.old_line, new_line: own.new_line })
        });
        let notes = self.notes.into_iter().filter(|own| !own.system).map(|own| ReviewNote {
            author: own.writer(),
            written_at_unix_ms: moment(&own.created_at),
            text: own.body.trim().to_owned(),
        });
        Written::Thread(ReviewThread {
            id: self.id,
            place,
            resolvable: !solved.is_empty(),
            resolved: !solved.is_empty() && solved.iter().all(|own| *own == Some(true)),
            notes: notes.collect(),
        })
    }
}
