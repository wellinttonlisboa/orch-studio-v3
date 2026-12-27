//! [`MergeRequestCode`].

use super::file_diff::FileDiff;
use super::review_thread::ReviewThread;

/// A commit that a merge request brings.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MergeRequestCommit {
    /// Beginning of its hash.
    pub short_id: String,
    /// First line of its message.
    pub title: String,
    /// Who made it.
    pub author: String,
}

/// Something that happened, in the words of the server.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MergeRequestActivity {
    /// Who.
    pub author: String,
    /// What.
    pub text: String,
    /// When.
    pub at_unix_ms: i64,
}

/// What a merge request changes, and what was said about it.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct MergeRequestCode {
    /// Files.
    pub files: Vec<FileDiff>,
    /// Commits, last first.
    pub commits: Vec<MergeRequestCommit>,
    /// Conversations, first written first.
    pub threads: Vec<ReviewThread>,
    /// What happened, first things first.
    pub activity: Vec<MergeRequestActivity>,
    /// Whether there is more than what was read.
    pub cut: bool,
}
