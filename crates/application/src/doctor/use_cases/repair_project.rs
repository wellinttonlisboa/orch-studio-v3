//! Repair project use case.

use domain::{CheckRemedy, InitProjectRequest, ProjectHealthStatus, ProjectId};

use crate::project::ports::{ProjectInitializer, ProjectRepairer, ProjectRepository};
use crate::shared::ports::PortError;

/// Solves a problem of a project.
pub struct RepairProjectCommand {
    /// Registered project id.
    pub project_id: String,
    /// What solves it.
    pub remedy: CheckRemedy,
}

/// Does what the app can solve alone. Nothing that exists is changed.
pub struct RepairProjectHandler<'a> {
    projects: &'a dyn ProjectRepository,
    initializer: &'a dyn ProjectInitializer,
    repairer: &'a dyn ProjectRepairer,
}

impl<'a> RepairProjectHandler<'a> {
    /// Creates the handler.
    #[must_use]
    pub const fn new(
        projects: &'a dyn ProjectRepository,
        initializer: &'a dyn ProjectInitializer,
        repairer: &'a dyn ProjectRepairer,
    ) -> Self {
        Self { projects, initializer, repairer }
    }

    /// Runs the use case.
    pub async fn handle(&self, command: RepairProjectCommand) -> Result<(), PortError> {
        let id = ProjectId::new(command.project_id).map_err(PortError::rejected)?;
        let project = self.projects.find_by_id(&id).await?;
        let project = project.ok_or_else(|| PortError::missing("project.not_found", ""))?;
        let path = project.path().clone();
        match command.remedy {
            CheckRemedy::PrepareProject => {
                let request = InitProjectRequest::new(path, None, false, id.as_str());
                self.initializer.initialize(&request).await?;
                let catalog = project.catalog().clone();
                let catalog = catalog.with_health_status(ProjectHealthStatus::Ready);
                self.projects.save(&project.with_catalog(catalog)).await
            }
            CheckRemedy::CreateAgentRules => self.repairer.create_agent_rules(&path).await,
            CheckRemedy::CreateConstitution => self.repairer.create_constitution(&path).await,
            CheckRemedy::CreateRepository => self.repairer.create_repository(&path).await,
            _ => Err(PortError::invalid("doctor.needs_person", "")),
        }
    }
}
