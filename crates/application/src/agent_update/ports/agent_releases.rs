//! [`AgentReleases`].

use async_trait::async_trait;
use domain::LatestVersionSource;

/// Asks for the newest version of a CLI.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct ReleaseQuestion {
    /// Program of the CLI, for when it is the one that knows.
    pub executable: String,
    /// Who is asked.
    pub source: LatestVersionSource,
}

/// What is known of the newest version.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KnownRelease {
    /// None when nobody answered.
    pub version: Option<String>,
    /// When it was asked.
    pub asked_at_unix_ms: u64,
}

/// Knows the newest versions. Nobody is asked again for a while, unless `fresh`.
#[async_trait]
pub trait AgentReleases: Send + Sync {
    /// One answer for each question, in the same order.
    async fn latest(&self, questions: &[ReleaseQuestion], fresh: bool) -> Vec<KnownRelease>;
}
