//! [`IncomingCommit`].

use super::commit_sha::CommitSha;
use super::registry_layer::RegistryLayer;

/// One commit that a sync would bring in.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IncomingCommit {
    sha: CommitSha,
    layer: RegistryLayer,
    summary: String,
    author: String,
    committed_at_unix_ms: u64,
}

impl IncomingCommit {
    /// Creates an incoming commit.
    #[must_use]
    pub fn new(
        sha: CommitSha,
        layer: RegistryLayer,
        summary: impl Into<String>,
        author: impl Into<String>,
        committed_at_unix_ms: u64,
    ) -> Self {
        Self { sha, layer, summary: summary.into(), author: author.into(), committed_at_unix_ms }
    }

    /// SHA.
    #[must_use]
    pub const fn sha(&self) -> &CommitSha {
        &self.sha
    }

    /// Layer.
    #[must_use]
    pub const fn layer(&self) -> RegistryLayer {
        self.layer
    }

    /// First line of the message.
    #[must_use]
    pub fn summary(&self) -> &str {
        &self.summary
    }

    /// Author name.
    #[must_use]
    pub fn author(&self) -> &str {
        &self.author
    }

    /// Commit time.
    #[must_use]
    pub const fn committed_at_unix_ms(&self) -> u64 {
        self.committed_at_unix_ms
    }
}
