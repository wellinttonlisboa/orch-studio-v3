//! [`ProjectRepository`] outbound port.

use async_trait::async_trait;
use orch_domain::{Project, ProjectId};

use crate::shared::ports::PortError;

/// Persists registered projects.
#[async_trait]
pub trait ProjectRepository: Send + Sync {
    /// Returns every stored project aggregate.
    async fn list(&self) -> Result<Vec<Project>, PortError>;

    /// Looks up one project by id.
    async fn find_by_id(&self, id: &ProjectId) -> Result<Option<Project>, PortError>;

    /// Inserts or replaces a project row.
    async fn save(&self, project: &Project) -> Result<(), PortError>;

    /// Deletes a project by id.
    async fn remove(&self, id: &ProjectId) -> Result<(), PortError>;
}
