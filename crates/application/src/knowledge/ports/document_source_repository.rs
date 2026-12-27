//! [`DocumentSourceRepository`].

use async_trait::async_trait;
use domain::{DocumentSources, ProjectId};

use crate::shared::ports::PortError;

/// Documents that were chosen for the memory of a project, by the team.
#[async_trait]
pub trait DocumentSourceRepository: Send + Sync {
    /// None when nobody chose yet.
    async fn load(&self, project_id: &ProjectId) -> Result<Option<DocumentSources>, PortError>;

    /// Replaces them.
    async fn save(
        &self,
        project_id: &ProjectId,
        sources: &DocumentSources,
    ) -> Result<(), PortError>;
}
