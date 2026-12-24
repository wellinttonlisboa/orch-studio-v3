//! Text file preview on the wire.

use orch_domain::ProjectFilePreview;
use serde::{Deserialize, Serialize};
use specta::Type;

/// Read-only preview of a text file in the worktree.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct ProjectFilePreviewDto {
    /// Path relative to project root.
    pub relative_path: String,
    /// On-disk byte size.
    pub size_bytes: u64,
    /// True when the file is treated as binary.
    pub is_binary: bool,
    /// True when UTF-8 content was truncated for transport.
    pub truncated: bool,
    /// UTF-8 text preview (may be empty for binary files).
    pub content: String,
}

impl From<ProjectFilePreview> for ProjectFilePreviewDto {
    fn from(value: ProjectFilePreview) -> Self {
        Self {
            relative_path: value.relative_path().to_owned(),
            size_bytes: value.size_bytes(),
            is_binary: value.is_binary(),
            truncated: value.truncated(),
            content: value.content().to_owned(),
        }
    }
}
