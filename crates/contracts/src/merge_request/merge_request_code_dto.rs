use domain::{
    DiffHunkLine, FileDiff, MergeRequestActivity, MergeRequestCode, MergeRequestCommit, ReviewNote,
    ReviewThread, ThreadPlace,
};
use serde::Serialize;
use specta::Type;

/// A line of a change.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
pub struct HunkLineDto {
    /// `context`, `added`, or `removed`.
    pub kind: String,
    /// Its number before.
    pub old_number: Option<u32>,
    /// Its number now.
    pub new_number: Option<u32>,
    /// The text.
    pub text: String,
}

/// What changed in a file.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
pub struct FileDiffDto {
    /// Its path.
    pub path: String,
    /// Its path before, when it was another one.
    pub previous_path: Option<String>,
    /// Lines added.
    pub added: u32,
    /// Lines removed.
    pub removed: u32,
    /// Parts of the file that changed, in order.
    pub hunks: Vec<Vec<HunkLineDto>>,
    /// Whether the server left the lines out, because they are too many.
    pub left_out: bool,
}

/// A commit that a merge request brings.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
pub struct MergeRequestCommitDto {
    /// Beginning of its hash.
    pub short_id: String,
    /// First line of its message.
    pub title: String,
    /// Who made it.
    pub author: String,
}

/// Line of the code that a conversation is about.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
pub struct ThreadPlaceDto {
    /// File.
    pub path: String,
    /// The number of the line before the change.
    pub old_line: Option<u32>,
    /// The number of the line now.
    pub new_line: Option<u32>,
}

/// Something that a person wrote in a review.
#[derive(Debug, Clone, PartialEq, Serialize, Type)]
pub struct ReviewNoteDto {
    /// Who.
    pub author: String,
    /// The text.
    pub text: String,
    /// When.
    pub written_at_unix_ms: f64,
}

/// A conversation of a review.
#[derive(Debug, Clone, PartialEq, Serialize, Type)]
pub struct ReviewThreadDto {
    /// Its id there.
    pub id: String,
    /// None for one about the whole merge request.
    pub place: Option<ThreadPlaceDto>,
    /// Whether it still waits for something.
    pub waits: bool,
    /// Whether it was marked as solved.
    pub resolved: bool,
    /// What was written, first written first.
    pub notes: Vec<ReviewNoteDto>,
}

/// Something that happened, in the words of the server.
#[derive(Debug, Clone, PartialEq, Serialize, Type)]
pub struct MergeRequestActivityDto {
    /// Who.
    pub author: String,
    /// What.
    pub text: String,
    /// When.
    pub at_unix_ms: f64,
}

/// What a merge request changes, and what was said about it.
#[derive(Debug, Clone, PartialEq, Serialize, Type)]
pub struct MergeRequestCodeDto {
    /// Files.
    pub files: Vec<FileDiffDto>,
    /// Commits, last first.
    pub commits: Vec<MergeRequestCommitDto>,
    /// Conversations, first written first.
    pub threads: Vec<ReviewThreadDto>,
    /// What happened, first things first.
    pub activity: Vec<MergeRequestActivityDto>,
    /// Whether there is more than what was read.
    pub cut: bool,
}

impl From<DiffHunkLine> for HunkLineDto {
    fn from(own: DiffHunkLine) -> Self {
        Self {
            kind: own.kind.as_str().to_owned(),
            old_number: own.old_number,
            new_number: own.new_number,
            text: own.text,
        }
    }
}

impl From<FileDiff> for FileDiffDto {
    fn from(own: FileDiff) -> Self {
        let small = |own: usize| u32::try_from(own).unwrap_or(u32::MAX);
        let (added, removed) = own.counts();
        let hunks = own.hunks.into_iter();
        Self {
            path: own.path,
            previous_path: own.previous_path,
            added: small(added),
            removed: small(removed),
            hunks: hunks.map(|own| own.into_iter().map(Into::into).collect()).collect(),
            left_out: own.left_out,
        }
    }
}

impl From<MergeRequestCommit> for MergeRequestCommitDto {
    fn from(own: MergeRequestCommit) -> Self {
        Self { short_id: own.short_id, title: own.title, author: own.author }
    }
}

impl From<ThreadPlace> for ThreadPlaceDto {
    fn from(own: ThreadPlace) -> Self {
        Self { path: own.path, old_line: own.old_line, new_line: own.new_line }
    }
}

impl From<ReviewNote> for ReviewNoteDto {
    #[allow(clippy::cast_precision_loss)]
    fn from(own: ReviewNote) -> Self {
        Self {
            author: own.author,
            text: own.text,
            written_at_unix_ms: own.written_at_unix_ms as f64,
        }
    }
}

impl From<ReviewThread> for ReviewThreadDto {
    fn from(own: ReviewThread) -> Self {
        Self {
            waits: own.waits(),
            id: own.id,
            place: own.place.map(Into::into),
            resolved: own.resolved,
            notes: own.notes.into_iter().map(Into::into).collect(),
        }
    }
}

impl From<MergeRequestActivity> for MergeRequestActivityDto {
    #[allow(clippy::cast_precision_loss)]
    fn from(own: MergeRequestActivity) -> Self {
        Self { author: own.author, text: own.text, at_unix_ms: own.at_unix_ms as f64 }
    }
}

impl From<MergeRequestCode> for MergeRequestCodeDto {
    fn from(own: MergeRequestCode) -> Self {
        Self {
            files: own.files.into_iter().map(Into::into).collect(),
            commits: own.commits.into_iter().map(Into::into).collect(),
            threads: own.threads.into_iter().map(Into::into).collect(),
            activity: own.activity.into_iter().map(Into::into).collect(),
            cut: own.cut,
        }
    }
}
