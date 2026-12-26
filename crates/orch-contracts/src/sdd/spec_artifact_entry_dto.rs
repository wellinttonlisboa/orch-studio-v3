//! Listed spec artifact wire type.

use orch_domain::SpecArtifactEntry;
use serde::{Deserialize, Serialize};
use specta::Type;

/// Spec-kit file entry.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct SpecArtifactEntryDto {
    /// Relative path.
    pub relative_path: String,
    /// File size in bytes.
    pub size_bytes: u64,
}

impl From<SpecArtifactEntry> for SpecArtifactEntryDto {
    fn from(value: SpecArtifactEntry) -> Self {
        Self { relative_path: value.relative_path, size_bytes: value.size_bytes }
    }
}
