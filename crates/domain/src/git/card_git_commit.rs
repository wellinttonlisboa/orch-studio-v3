//! [`CardGitCommit`] — one commit already on the card branch.

/// A commit that is already on the branch of a card.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CardGitCommit {
    sha: String,
    subject: String,
    author: String,
}

impl CardGitCommit {
    /// Builds a commit row.
    #[must_use]
    pub fn new(
        sha: impl Into<String>,
        subject: impl Into<String>,
        author: impl Into<String>,
    ) -> Self {
        Self { sha: sha.into(), subject: subject.into(), author: author.into() }
    }

    /// Full commit sha.
    #[must_use]
    pub fn sha(&self) -> &str {
        &self.sha
    }

    /// First line of the message.
    #[must_use]
    pub fn subject(&self) -> &str {
        &self.subject
    }

    /// Author name.
    #[must_use]
    pub fn author(&self) -> &str {
        &self.author
    }
}
