//! File delta row in a rewind preview.

/// One file affected by a file-scoped rewind.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RewindFileChange {
    /// Repository-relative path.
    pub path: String,
    /// Short summary (`restored`, `modified`, …).
    pub change_kind: String,
}
