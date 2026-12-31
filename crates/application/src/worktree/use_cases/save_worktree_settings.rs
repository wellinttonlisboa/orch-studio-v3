//! [`SaveWorktreeSettingsHandler`].

use crate::project::ports::ProjectRepository;
use crate::shared::ports::PortError;
use crate::worktree::ports::WorktreeSettingsRepository;
use domain::{CopyOnWriteClone, ProjectId, ProjectPath, WorktreeOnCreate, WorktreeProjectSettings};

/// New settings of a project.
pub struct SaveWorktreeSettingsCommand {
    /// Project.
    pub project_id: String,
    /// Create a worktree when a card is created.
    pub on_create: bool,
    /// Clone heavy untracked folders.
    pub copy_on_write: bool,
}

/// Writes **Worktree on create** and copy-on-write.
pub struct SaveWorktreeSettingsHandler<'a> {
    projects: &'a dyn ProjectRepository,
    settings: &'a dyn WorktreeSettingsRepository,
}

impl<'a> SaveWorktreeSettingsHandler<'a> {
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
        command: SaveWorktreeSettingsCommand,
    ) -> Result<WorktreeProjectSettings, PortError> {
        let id = ProjectId::new(command.project_id).map_err(PortError::rejected)?;
        let project = self
            .projects
            .find_by_id(&id)
            .await?
            .ok_or_else(|| PortError::missing("project.not_found", ""))?;
        let path = ProjectPath::new(project.path().as_str()).map_err(PortError::rejected)?;
        let settings = WorktreeProjectSettings {
            on_create: WorktreeOnCreate::from_stored(Some(command.on_create)),
            copy_on_write: CopyOnWriteClone::from_stored(Some(command.copy_on_write)),
        };
        self.settings.save(&path, settings).await?;
        Ok(settings)
    }
}
