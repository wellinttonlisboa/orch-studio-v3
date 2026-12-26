//! [`GitBranchName`] — validated git ref name for branches.

use super::error::GitError;

/// A local or remote-tracking branch name safe for git CLI arguments.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct GitBranchName(String);

impl GitBranchName {
    /// Parses and validates a branch name (rejects flag injection and invalid ref syntax).
    pub fn new(raw: impl Into<String>) -> Result<Self, GitError> {
        let value = raw.into();
        if value != value.trim() {
            return Err(GitError::InvalidBranchName(
                "branch name must not have leading or trailing whitespace".to_owned(),
            ));
        }
        validate_branch_name(&value)?;
        Ok(Self(value))
    }

    /// Borrow the validated branch name.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

fn validate_branch_name(raw: &str) -> Result<(), GitError> {
    if raw.is_empty() {
        return Err(GitError::InvalidBranchName("empty branch name".to_owned()));
    }
    if raw.starts_with('-') {
        return Err(GitError::InvalidBranchName("branch name must not start with '-'".to_owned()));
    }
    if raw.contains("..") {
        return Err(GitError::InvalidBranchName("branch name must not contain '..'".to_owned()));
    }
    if raw.chars().any(char::is_control) || raw.chars().any(char::is_whitespace) {
        return Err(GitError::InvalidBranchName(
            "branch name must not contain whitespace or control characters".to_owned(),
        ));
    }
    if raw.contains("@{") || raw.ends_with('.') || raw.ends_with('/') {
        return Err(GitError::InvalidBranchName(
            "branch name contains invalid ref characters".to_owned(),
        ));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_typical_branch_names() {
        assert!(GitBranchName::new("develop").is_ok());
        assert!(GitBranchName::new("feature/card-1-slug").is_ok());
    }

    #[test]
    fn rejects_flag_injection() {
        assert!(matches!(
            GitBranchName::new("--output=/tmp/evil"),
            Err(GitError::InvalidBranchName(_))
        ));
    }

    #[test]
    fn rejects_traversal_patterns() {
        assert!(GitBranchName::new("../main").is_err());
    }

    #[test]
    fn rejects_leading_trailing_whitespace() {
        assert!(GitBranchName::new(" develop").is_err());
        assert!(GitBranchName::new("develop ").is_err());
    }
}
