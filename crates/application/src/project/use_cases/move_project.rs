//! Move project use case.

use domain::{Project, ProjectId, ProjectPath};

use crate::project::ports::{ProjectRepository, ProjectWorkspace};
use crate::shared::ports::PortError;

/// Tells where the folder of a project is now.
pub struct MoveProjectCommand {
    /// Registered project id.
    pub project_id: String,
    /// The folder.
    pub path: String,
}

/// Follows a folder that a person moved or renamed. The project keeps everything else.
pub struct MoveProjectHandler<'a> {
    projects: &'a dyn ProjectRepository,
    workspace: &'a dyn ProjectWorkspace,
}

impl<'a> MoveProjectHandler<'a> {
    /// Creates the handler.
    #[must_use]
    pub const fn new(
        projects: &'a dyn ProjectRepository,
        workspace: &'a dyn ProjectWorkspace,
    ) -> Self {
        Self { projects, workspace }
    }

    /// Runs the use case.
    pub async fn handle(&self, command: MoveProjectCommand) -> Result<Project, PortError> {
        let id = ProjectId::new(command.project_id).map_err(PortError::rejected)?;
        let path = ProjectPath::new(command.path.trim()).map_err(PortError::rejected)?;
        let project = self.projects.find_by_id(&id).await?;
        let project = project.ok_or_else(|| PortError::missing("project.not_found", ""))?;
        if !self.workspace.is_directory(&path).await? {
            return Err(PortError::invalid("project.not_a_folder", ""));
        }
        let wanted = self.workspace.try_canonicalize(&path).await;
        for other in self.projects.list().await?.iter().filter(|own| own.id() != &id) {
            let same = other.path() == &path
                || (wanted.is_some()
                    && self.workspace.try_canonicalize(other.path()).await == wanted);
            if same {
                let name = other.display_name().as_str();
                return Err(PortError::invalid("project.folder_in_use", name));
            }
        }
        let project = project.moved_to(path);
        self.projects.save(&project).await?;
        Ok(project)
    }
}
