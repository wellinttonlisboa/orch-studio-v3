//! [`ChangesetHost`].

use async_trait::async_trait;

use crate::shared::ports::PortError;

/// Draft PRs of a linked changeset. Nothing merges by itself.
#[async_trait]
pub trait ChangesetHost: Send + Sync {
    /// Opens a Draft PR for the card branch. Returns the label shown in the UI.
    async fn open_draft(
        &self,
        project_id: &str,
        branch: &str,
        title: &str,
    ) -> Result<String, PortError>;

    /// Closes a Draft PR.
    async fn close_draft(&self, project_id: &str, pull_request: &str) -> Result<(), PortError>;
}
