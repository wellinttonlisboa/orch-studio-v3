//! [`ChangeKind`].

/// How an item changed between two commits.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChangeKind {
    /// Present only after the sync.
    Added,
    /// Present on both sides with different content.
    Changed,
    /// Present only before the sync.
    Removed,
}

impl ChangeKind {
    /// Wire id.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Added => "added",
            Self::Changed => "changed",
            Self::Removed => "removed",
        }
    }
}
