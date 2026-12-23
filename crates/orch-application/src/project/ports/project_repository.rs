//! [`ProjectRepository`] outbound port.

use async_trait::async_trait;
use orch_domain::Project;

use crate::shared::ports::PortError;

/// Lists registered projects.
#[async_trait]
pub trait ProjectRepository: Send + Sync {
    /// Returns every stored project aggregate.
    async fn list(&self) -> Result<Vec<Project>, PortError>;
}
