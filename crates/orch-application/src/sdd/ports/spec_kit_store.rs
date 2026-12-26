//! [`SpecKitStore`] — card spec-kit artifact I/O.

use async_trait::async_trait;
use orch_domain::{Card, ProjectId, SpecArtifactEntry, SpecArtifactPath};

use crate::shared::ports::PortError;

/// Lists, reads, and writes artifacts under a card spec workspace.
#[async_trait]
pub trait SpecKitStore: Send + Sync {
    /// Lists relative artifact paths under the card spec root.
    async fn list_artifacts(
        &self,
        project_id: &ProjectId,
        card: &Card,
    ) -> Result<Vec<SpecArtifactEntry>, PortError>;

    /// Reads one artifact body.
    async fn read(
        &self,
        project_id: &ProjectId,
        card: &Card,
        path: &SpecArtifactPath,
    ) -> Result<String, PortError>;

    /// Writes one artifact body (creates parent dirs).
    async fn write(
        &self,
        project_id: &ProjectId,
        card: &Card,
        path: &SpecArtifactPath,
        content: &str,
    ) -> Result<(), PortError>;

    /// Reads the effective project constitution when present.
    async fn read_constitution(&self, project_id: &ProjectId) -> Result<Option<String>, PortError>;
}
