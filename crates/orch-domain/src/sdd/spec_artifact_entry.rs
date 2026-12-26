//! [`SpecArtifactEntry`] — listed file under a card spec tree.

/// One artifact file relative to the card spec root.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SpecArtifactEntry {
    /// POSIX relative path (e.g. `spec.md`, `contracts/api.md`).
    pub relative_path: String,
    /// Byte length on disk when known.
    pub size_bytes: u64,
}

impl SpecArtifactEntry {
    /// Constructs a list row.
    #[must_use]
    pub fn new(relative_path: String, size_bytes: u64) -> Self {
        Self { relative_path, size_bytes }
    }
}
