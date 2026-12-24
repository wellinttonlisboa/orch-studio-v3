//! [`ProjectFilePreview`] — read-only text preview metadata.

use super::error::ProjectFileError;

/// Preview payload for a project text file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProjectFilePreview {
    relative_path: String,
    size_bytes: u64,
    is_binary: bool,
    truncated: bool,
    content: String,
}

impl ProjectFilePreview {
    /// Creates a preview snapshot.
    pub fn new(
        relative_path: impl Into<String>,
        size_bytes: u64,
        is_binary: bool,
        truncated: bool,
        content: impl Into<String>,
    ) -> Result<Self, ProjectFileError> {
        let relative_path = relative_path.into();
        if relative_path.trim().is_empty() || relative_path.contains("..") {
            return Err(ProjectFileError::InvalidRelativePath(relative_path));
        }
        let content = content.into();
        Ok(Self { relative_path, size_bytes, is_binary, truncated, content })
    }

    /// Path relative to the project root.
    #[must_use]
    pub fn relative_path(&self) -> &str {
        &self.relative_path
    }

    /// File size on disk in bytes.
    #[must_use]
    pub const fn size_bytes(&self) -> u64 {
        self.size_bytes
    }

    /// True when the file cannot be shown as UTF-8 text.
    #[must_use]
    pub const fn is_binary(&self) -> bool {
        self.is_binary
    }

    /// True when `content` was truncated for preview limits.
    #[must_use]
    pub const fn truncated(&self) -> bool {
        self.truncated
    }

    /// UTF-8 preview body (empty when [`Self::is_binary`]).
    #[must_use]
    pub fn content(&self) -> &str {
        &self.content
    }
}
