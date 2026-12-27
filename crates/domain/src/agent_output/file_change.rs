//! [`FileChange`].

use super::{DiffLine, DiffLineKind};

/// Longest change kept line by line; the counts are always of the whole change.
const MAX_LINES: usize = 400;

/// What happened to one file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FileChange {
    /// Path, relative to the working folder when inside it.
    pub path: String,
    /// Created, modified, or deleted.
    pub kind: FileChangeKind,
    /// Lines added, when the CLI tells enough to count them.
    pub added: Option<u32>,
    /// Lines removed, when the CLI tells enough to count them.
    pub removed: Option<u32>,
    /// The lines, empty when the CLI does not tell them.
    pub lines: Vec<DiffLine>,
}

impl FileChange {
    /// A change whose lines are unknown.
    #[must_use]
    pub const fn named(path: String, kind: FileChangeKind) -> Self {
        Self { path, kind, added: None, removed: None, lines: Vec::new() }
    }

    /// A change counted from its lines.
    #[must_use]
    pub fn with_lines(path: String, kind: FileChangeKind, mut lines: Vec<DiffLine>) -> Self {
        let count = |kind| lines.iter().filter(|line| line.kind == kind).count();
        let (added, removed) = (count(DiffLineKind::Added), count(DiffLineKind::Removed));
        lines.truncate(MAX_LINES);
        let count = |lines| Some(u32::try_from(lines).unwrap_or(u32::MAX));
        Self { path, kind, added: count(added), removed: count(removed), lines }
    }
}

/// How a file changed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FileChangeKind {
    /// It did not exist.
    Created,
    /// It existed.
    Modified,
    /// It is gone.
    Deleted,
}

impl FileChangeKind {
    /// Stable token.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Created => "created",
            Self::Modified => "modified",
            Self::Deleted => "deleted",
        }
    }
}
