//! [`ProjectFileEntry`] — one row in a directory listing.

use super::error::ProjectFileError;

/// A single file or directory inside a project worktree listing.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProjectFileEntry {
    name: String,
    relative_path: String,
    is_directory: bool,
}

impl ProjectFileEntry {
    /// Creates a listing row.
    pub fn new(
        name: impl Into<String>,
        relative_path: impl Into<String>,
        is_directory: bool,
    ) -> Result<Self, ProjectFileError> {
        let name = name.into();
        let relative_path = relative_path.into();
        if name.trim().is_empty() || relative_path.trim().is_empty() {
            return Err(ProjectFileError::InvalidRelativePath(relative_path));
        }
        if relative_path.contains("..") {
            return Err(ProjectFileError::InvalidRelativePath(relative_path));
        }
        Ok(Self { name, relative_path, is_directory })
    }

    /// Base name for display.
    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Path relative to the project root (`/` separators).
    #[must_use]
    pub fn relative_path(&self) -> &str {
        &self.relative_path
    }

    /// Whether this entry is a directory.
    #[must_use]
    pub const fn is_directory(&self) -> bool {
        self.is_directory
    }
}
