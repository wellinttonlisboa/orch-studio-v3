//! Customize project use case.

use domain::{DisplayName, Project, ProjectIcon, ProjectId};

use crate::project::ports::ProjectRepository;
use crate::shared::ports::PortError;

/// How a project shows in the app.
pub struct CustomizeProjectCommand {
    /// Registered project id.
    pub project_id: String,
    /// Its name.
    pub display_name: String,
    /// Its icon, or none to have one made from the name.
    pub icon: Option<ProjectIcon>,
}

/// Changes the name and the icon of a project, on this computer.
pub struct CustomizeProjectHandler<'a> {
    projects: &'a dyn ProjectRepository,
}

impl<'a> CustomizeProjectHandler<'a> {
    /// Creates the handler.
    #[must_use]
    pub const fn new(projects: &'a dyn ProjectRepository) -> Self {
        Self { projects }
    }

    /// Runs the use case.
    pub async fn handle(&self, command: CustomizeProjectCommand) -> Result<Project, PortError> {
        let id = ProjectId::new(command.project_id).map_err(PortError::rejected)?;
        let name = DisplayName::new(command.display_name.trim()).map_err(PortError::rejected)?;
        let project = self.projects.find_by_id(&id).await?;
        let project = project.ok_or_else(|| PortError::missing("project.not_found", ""))?;
        let catalog = project.catalog().clone().with_icon(command.icon);
        let project = project.renamed(name).with_catalog(catalog);
        self.projects.save(&project).await?;
        Ok(project)
    }
}
