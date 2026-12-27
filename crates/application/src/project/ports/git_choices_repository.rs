//! [`GitChoicesRepository`].

use async_trait::async_trait;
use domain::{GitChoices, ProjectPath};

use crate::shared::ports::PortError;

/// Keeps what was chosen about Git: for a project in its own folder, or for every project on this
/// computer.
#[async_trait]
pub trait GitChoicesRepository: Send + Sync {
    /// Choices of a project or, without one, the general ones.
    async fn load(&self, project: Option<&ProjectPath>) -> Result<GitChoices, PortError>;

    /// Replaces them.
    async fn save(
        &self,
        project: Option<&ProjectPath>,
        choices: &GitChoices,
    ) -> Result<(), PortError>;
}
