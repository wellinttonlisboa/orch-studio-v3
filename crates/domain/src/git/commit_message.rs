//! [`CommitMessage`] value object.

use super::error::GitError;

/// Non-empty git commit message.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CommitMessage(String);

impl CommitMessage {
    /// Validates and constructs a commit message.
    pub fn new(raw: impl Into<String>) -> Result<Self, GitError> {
        let value = raw.into();
        if value.trim().is_empty() {
            return Err(GitError::EmptyCommitMessage);
        }
        Ok(Self(value))
    }

    /// Borrow the message body.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

#[cfg(test)]
mod tests {
    use super::CommitMessage;
    use crate::git::GitError;

    #[test]
    fn rejects_empty_message() {
        assert_eq!(CommitMessage::new("  ").unwrap_err(), GitError::EmptyCommitMessage);
    }
}
