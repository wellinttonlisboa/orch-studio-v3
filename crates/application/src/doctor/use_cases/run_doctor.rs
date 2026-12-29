//! Run doctor use case.

use domain::{DoctorReport, ProjectId};

use super::check_computer::check_computer;
use super::check_project::check_project;
use super::project_facts::ProjectFactsReader;
use crate::agent::ports::InstalledAgentsStore;
use crate::doctor::ports::EnvironmentProbe;
use crate::project::ports::ProjectRepository;
use crate::shared::ports::{Clock, PortError};

/// Requests a global or project-scoped doctor run.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RunDoctorQuery {
    /// When set, the project is checked too.
    pub project_id: Option<String>,
    /// Looks for the agents again, instead of telling the ones found before.
    pub look_again: bool,
}

/// Result payload.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RunDoctorOutput {
    /// Complete diagnostic report.
    pub report: DoctorReport,
}

/// Checks this computer and, when asked, a project.
pub struct RunDoctorHandler<'a> {
    /// Checks of the system.
    pub environment: &'a dyn EnvironmentProbe,
    /// Agents of this computer.
    pub agents: &'a dyn InstalledAgentsStore,
    /// Tells when it was checked.
    pub clock: &'a dyn Clock,
    /// Registered projects.
    pub projects: &'a dyn ProjectRepository,
    /// Reads a project.
    pub facts: ProjectFactsReader<'a>,
}

impl RunDoctorHandler<'_> {
    /// Runs the use case.
    pub async fn handle(&self, query: RunDoctorQuery) -> Result<RunDoctorOutput, PortError> {
        let project_id =
            query.project_id.map(ProjectId::new).transpose().map_err(PortError::rejected)?;
        let project = match &project_id {
            Some(id) => {
                let found = self.projects.find_by_id(id).await?;
                Some(found.ok_or_else(|| PortError::missing("project.not_found", ""))?)
            }
            None => None,
        };
        let agents = if query.look_again {
            self.agents.rescan_installed().await?
        } else {
            self.agents.list_installed().await?
        };
        let mut checks = check_computer(self.environment, &agents).await?;
        if let Some(project) = &project {
            checks.extend(check_project(project, &self.facts.read(project).await?)?);
        }
        let report = DoctorReport::from_checks(project_id, checks, self.clock.unix_millis());
        Ok(RunDoctorOutput { report })
    }
}
