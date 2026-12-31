//! [`CardGitPath`] — a path inside a card worktree.

use super::error::GitError;

/// Relative path of a file that a card git action may touch.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct CardGitPath(String);

impl CardGitPath {
    /// Accepts a worktree-relative path. Absolute paths, `..`, and `.git` are refused.
    pub fn new(raw: impl Into<String>) -> Result<Self, GitError> {
        let value = raw.into();
        let trimmed = value.trim();
        if trimmed.is_empty() {
            return Err(GitError::InvalidPath(value));
        }
        if trimmed.starts_with('/') || trimmed.starts_with('\\') {
            return Err(GitError::InvalidPath(trimmed.to_owned()));
        }
        if trimmed.contains('\0') {
            return Err(GitError::InvalidPath(trimmed.to_owned()));
        }
        let normalized = trimmed.replace('\\', "/");
        if normalized.split('/').any(|part| part.is_empty() || part == "." || part == "..") {
            return Err(GitError::InvalidPath(trimmed.to_owned()));
        }
        if normalized == ".git" || normalized.starts_with(".git/") {
            return Err(GitError::InvalidPath(trimmed.to_owned()));
        }
        Ok(Self(normalized))
    }

    /// Worktree-relative path.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

#[cfg(test)]
mod tests {
    use super::CardGitPath;
    use crate::git::GitError;

    #[test]
    fn accepts_a_nested_file() {
        let path = CardGitPath::new("src/RetryPolicy.java").expect("path");
        assert_eq!(path.as_str(), "src/RetryPolicy.java");
    }

    #[test]
    fn refuses_parent_and_git_dir() {
        assert_eq!(
            CardGitPath::new("../secret").unwrap_err(),
            GitError::InvalidPath("../secret".to_owned())
        );
        assert_eq!(
            CardGitPath::new(".git/config").unwrap_err(),
            GitError::InvalidPath(".git/config".to_owned())
        );
        assert_eq!(
            CardGitPath::new("/etc/passwd").unwrap_err(),
            GitError::InvalidPath("/etc/passwd".to_owned())
        );
    }
}
