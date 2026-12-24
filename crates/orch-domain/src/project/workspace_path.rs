//! [`WorkspacePath`] filesystem path for clone destinations.

use super::error::ProjectError;

/// Non-empty directory path used when cloning or preparing workspaces.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WorkspacePath(String);

impl WorkspacePath {
    /// Constructs after rejecting blank input.
    pub fn new(raw: impl Into<String>) -> Result<Self, ProjectError> {
        let value = raw.into();
        if value.trim().is_empty() {
            return Err(ProjectError::InvalidWorkspacePath(value));
        }
        if value.contains("..") {
            return Err(ProjectError::InvalidWorkspacePath(value));
        }
        Ok(Self(value))
    }

    /// Borrow the path string.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

#[cfg(test)]
mod tests {
    use super::WorkspacePath;

    #[test]
    fn rejects_blank_path() {
        assert!(WorkspacePath::new("   ").is_err());
    }

    #[test]
    fn rejects_traversal() {
        assert!(WorkspacePath::new("/tmp/../escape").is_err());
    }
}
