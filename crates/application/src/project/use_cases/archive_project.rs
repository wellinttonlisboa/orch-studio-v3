//! Archive project use case.

use domain::{AgentRunStatus, Project, ProjectId};

use crate::agent_run::ports::AgentRunRegistry;
use crate::project::ports::ProjectRepository;
use crate::shared::ports::{Clock, PortError, domain_unix_ms};

/// Puts a project away, or brings it back.
pub struct ArchiveProjectCommand {
    /// Registered project id.
    pub project_id: String,
    /// Whether it goes away.
    pub archived: bool,
}

/// Takes a project out of sight without losing anything of it.
pub struct ArchiveProjectHandler<'a> {
    projects: &'a dyn ProjectRepository,
    runs: &'a dyn AgentRunRegistry,
    clock: &'a dyn Clock,
}

impl<'a> ArchiveProjectHandler<'a> {
    /// Creates the handler.
    #[must_use]
    pub const fn new(
        projects: &'a dyn ProjectRepository,
        runs: &'a dyn AgentRunRegistry,
        clock: &'a dyn Clock,
    ) -> Self {
        Self { projects, runs, clock }
    }

    /// Refused while an agent works in the project: nobody would see it.
    pub async fn handle(&self, command: ArchiveProjectCommand) -> Result<Project, PortError> {
        let id = ProjectId::new(command.project_id).map_err(PortError::rejected)?;
        let project = self.projects.find_by_id(&id).await?;
        let project = project.ok_or_else(|| PortError::missing("project.not_found", ""))?;
        if command.archived {
            let runs = self.runs.list_for_project(&id).await?;
            if runs.iter().any(|run| run.status() == AgentRunStatus::Running) {
                let subject = project.display_name().as_str().to_owned();
                return Err(PortError::Refused { code: "project.agent_working", subject });
            }
        }
        let now = domain_unix_ms(self.clock)?;
        let catalog = project.catalog().clone().with_archived_at(command.archived.then_some(now));
        let project = project.with_catalog(catalog);
        self.projects.save(&project).await?;
        Ok(project)
    }
}
