//! Directory listing row on the wire.

use orch_domain::ProjectFileEntry;
use serde::{Deserialize, Serialize};
use specta::Type;

/// File or directory entry relative to the project root.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct ProjectFileEntryDto {
    /// Base name (not a full path).
    pub name: String,
    /// Path relative to project root.
    pub relative_path: String,
    /// True when the entry is a directory.
    pub is_directory: bool,
}

impl From<ProjectFileEntry> for ProjectFileEntryDto {
    fn from(value: ProjectFileEntry) -> Self {
        Self {
            name: value.name().to_owned(),
            relative_path: value.relative_path().to_owned(),
            is_directory: value.is_directory(),
        }
    }
}
