//! [`IssueSourceRepository`].

use domain::{IssueSource, ProjectId, TrackerAddress};

use crate::shared::ports::PortError;

/// Keeps where the issues of each project come from.
#[async_trait::async_trait]
pub trait IssueSourceRepository: Send + Sync {
    /// What the team chose. None when it did not choose yet.
    async fn load(&self, project_id: &ProjectId) -> Result<Option<IssueSource>, PortError>;

    /// Keeps the choice, or drops it.
    async fn save(
        &self,
        project_id: &ProjectId,
        source: Option<&IssueSource>,
    ) -> Result<(), PortError>;

    /// The last address that a person of this computer gave a key for in the project.
    async fn trusted_address(
        &self,
        project_id: &ProjectId,
    ) -> Result<Option<TrackerAddress>, PortError>;

    /// Keeps that address, only on this computer.
    async fn trust_address(
        &self,
        project_id: &ProjectId,
        address: &TrackerAddress,
    ) -> Result<(), PortError>;
}
