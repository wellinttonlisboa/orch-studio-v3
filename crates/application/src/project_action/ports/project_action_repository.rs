//! [`ProjectActionRepository`].

use async_trait::async_trait;
use domain::{ProjectAction, ProjectActionId, ProjectId};

use crate::shared::ports::PortError;

/// Actions of the projects, of the team and of the person.
#[async_trait]
pub trait ProjectActionRepository: Send + Sync {
    /// The ones of the team first, in the order that they were made.
    async fn list(&self, project_id: &ProjectId) -> Result<Vec<ProjectAction>, PortError>;

    /// Keeps an action where its owner has them, and nowhere else. When it is the main one, the
    /// others of the same owner are not anymore. A trusted one may run from now on.
    async fn save(&self, project_id: &ProjectId, action: &ProjectAction) -> Result<(), PortError>;

    /// Removes an action. One that is gone is no error.
    async fn delete(&self, project_id: &ProjectId, id: &ProjectActionId) -> Result<(), PortError>;
}
