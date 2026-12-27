//! [`ProjectPath`] value object.

use super::error::ProjectError;

/// Non-empty filesystem path for a project workspace root.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProjectPath(String);

impl ProjectPath {
    /// Constructs a path after rejecting blank input.
    pub fn new(raw: impl Into<String>) -> Result<Self, ProjectError> {
        let value = raw.into();
        if value.trim().is_empty() {
            return Err(ProjectError::InvalidProjectPath(value));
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
    use super::ProjectPath;

    #[test]
    fn rejects_blank_path() {
        assert!(ProjectPath::new("   ").is_err());
    }
}
