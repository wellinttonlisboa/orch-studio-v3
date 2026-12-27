//! [`ShellWorkingDirectory`] value object.

use super::error::TerminalError;

/// Non-empty working directory for an interactive shell (rejects `..`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ShellWorkingDirectory(String);

impl ShellWorkingDirectory {
    /// Constructs a path after rejecting blank input and parent traversal.
    pub fn new(raw: impl Into<String>) -> Result<Self, TerminalError> {
        let value = raw.into();
        if value.trim().is_empty() {
            return Err(TerminalError::InvalidWorkingDirectory(value));
        }
        if value.contains('\0') {
            return Err(TerminalError::InvalidWorkingDirectory(value));
        }
        if value.contains("..") {
            return Err(TerminalError::InvalidWorkingDirectory(value));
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
    use super::ShellWorkingDirectory;

    #[test]
    fn rejects_blank_path() {
        assert!(ShellWorkingDirectory::new("   ").is_err());
    }

    #[test]
    fn rejects_null_bytes() {
        assert!(ShellWorkingDirectory::new("/tmp\0evil").is_err());
    }

    #[test]
    fn rejects_parent_traversal() {
        assert!(ShellWorkingDirectory::new("../etc").is_err());
        assert!(ShellWorkingDirectory::new("foo/../bar").is_err());
    }

    #[test]
    fn accepts_normal_path() {
        let dir = ShellWorkingDirectory::new("/home/user/projects").expect("path");
        assert_eq!(dir.as_str(), "/home/user/projects");
    }
}
