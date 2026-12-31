//! [`GetWorktreeSettingsHandler`].

use crate::project::ports::ProjectRepository;
use crate::shared::ports::PortError;
use crate::worktree::ports::WorktreeSettingsRepository;
use domain::{ProjectId, ProjectPath, WorktreeProjectSettings};

/// Settings of one project.
pub struct GetWorktreeSettingsQuery {
    /// Project.
    pub project_id: String,
}

/// Settings payload.
pub struct GetWorktreeSettingsOutput {
    /// Settings.
    pub settings: WorktreeProjectSettings,
}

/// Reads **Worktree on create** and copy-on-write.
pub struct GetWorktreeSettingsHandler<'a> {
    projects: &'a dyn ProjectRepository,
    settings: &'a dyn WorktreeSettingsRepository,
}

impl<'a> GetWorktreeSettingsHandler<'a> {
    /// Creates the handler.
    #[must_use]
    pub const fn new(
        projects: &'a dyn ProjectRepository,
        settings: &'a dyn WorktreeSettingsRepository,
    ) -> Self {
        Self { projects, settings }
    }

    /// Runs the use case.
    pub async fn handle(
        &self,
        query: GetWorktreeSettingsQuery,
    ) -> Result<GetWorktreeSettingsOutput, PortError> {
        let id = ProjectId::new(query.project_id).map_err(PortError::rejected)?;
        let project = self
            .projects
            .find_by_id(&id)
            .await?
            .ok_or_else(|| PortError::missing("project.not_found", ""))?;
        let path = ProjectPath::new(project.path().as_str()).map_err(PortError::rejected)?;
        Ok(GetWorktreeSettingsOutput { settings: self.settings.load(&path).await? })
    }
}
