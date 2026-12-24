//! [`ShellWorkingDirectoryResolver`] port.

use async_trait::async_trait;
use orch_domain::{ProjectId, ProjectPath, ShellWorkingDirectory};

use crate::shared::ports::PortError;

/// Resolves terminal cwd for project-scoped or global sessions.
#[async_trait]
pub trait ShellWorkingDirectoryResolver: Send + Sync {
    /// Default cwd when no project and no explicit directory are given.
    fn default_global_cwd(&self) -> Result<ShellWorkingDirectory, PortError>;

    /// Resolves the spawn cwd from optional project and directory hints.
    async fn resolve(
        &self,
        project_id: Option<&ProjectId>,
        working_directory: Option<&ShellWorkingDirectory>,
    ) -> Result<ProjectPath, PortError>;
}
