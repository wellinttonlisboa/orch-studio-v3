//! [`WorktreeSettingsRepository`].

use async_trait::async_trait;
use domain::{ProjectPath, WorktreeProjectSettings};

use crate::shared::ports::PortError;

/// Worktree choices of a project, in `.code/project.toml`.
#[async_trait]
pub trait WorktreeSettingsRepository: Send + Sync {
    /// Settings of the project. Missing fields follow the defaults.
    async fn load(&self, project: &ProjectPath) -> Result<WorktreeProjectSettings, PortError>;

    /// Replaces the settings.
    async fn save(
        &self,
        project: &ProjectPath,
        settings: WorktreeProjectSettings,
    ) -> Result<(), PortError>;
}
