//! [`CopyPreparation`].

use async_trait::async_trait;
use domain::ProjectId;

use crate::shared::ports::PortError;

/// What a new copy of a project needs before an agent works there, such as its dependencies.
#[async_trait]
pub trait CopyPreparation: Send + Sync {
    /// Commands to run in a folder, in order. None when it is ready.
    async fn commands(
        &self,
        project_id: &ProjectId,
        folder: &str,
    ) -> Result<Vec<String>, PortError>;

    /// All of them went well.
    async fn done(&self, folder: &str);
}
