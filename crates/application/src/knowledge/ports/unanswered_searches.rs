//! [`UnansweredSearches`].

use async_trait::async_trait;
use domain::{AgentRunOwner, ProjectId, UnansweredSearch};

use crate::shared::ports::PortError;

/// What agents looked for and nobody wrote.
#[async_trait]
pub trait UnansweredSearches: Send + Sync {
    /// Counts one more time.
    async fn add(
        &self,
        project_id: &ProjectId,
        owner: &AgentRunOwner,
        text: &str,
        now_unix_ms: i64,
    ) -> Result<(), PortError>;

    /// The ones of a project, the latest first.
    async fn list(&self, project_id: &ProjectId) -> Result<Vec<UnansweredSearch>, PortError>;

    /// Forgets one, by its text. Capitals make no difference.
    async fn forget(&self, project_id: &ProjectId, text: &str) -> Result<(), PortError>;
}
