//! [`AgentUpdatePorts`].

use domain::AgentRunStatus;

use super::ports::{AgentReleases, AgentUpdateDesk, AgentUpdateRunner};
use crate::agent::ports::{AgentRegistry, InstalledAgentsStore};
use crate::agent_run::ports::AgentRunRegistry;
use crate::project::ports::ProjectRepository;
use crate::shared::ports::PortError;

/// What the updates of the CLIs are made with.
#[derive(Clone, Copy)]
pub struct AgentUpdatePorts<'a> {
    /// Where each CLI comes from.
    pub registry: &'a dyn AgentRegistry,
    /// CLIs of this computer.
    pub installed: &'a dyn InstalledAgentsStore,
    /// Newest versions.
    pub releases: &'a dyn AgentReleases,
    /// Updates that were asked for.
    pub desk: &'a dyn AgentUpdateDesk,
    /// Runs their commands.
    pub runner: &'a dyn AgentUpdateRunner,
    /// Projects of this computer.
    pub projects: &'a dyn ProjectRepository,
    /// Who works now.
    pub runs: &'a dyn AgentRunRegistry,
}

impl AgentUpdatePorts<'_> {
    /// Slugs of the CLIs at work now, one for each run.
    pub(super) async fn at_work(&self) -> Result<Vec<String>, PortError> {
        let mut found = Vec::new();
        for project in self.projects.list().await? {
            let runs = self.runs.list_for_project(project.id()).await?;
            let working = runs.iter().filter(|own| own.status() == AgentRunStatus::Running);
            found.extend(working.map(|own| own.provider_slug().to_owned()));
        }
        Ok(found)
    }
}
