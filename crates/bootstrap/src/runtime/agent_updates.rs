//! Newer versions of the agent CLIs.

use std::sync::Arc;

use application::agent_update::AgentUpdatePorts;
use application::agent_update::ports::{AgentReleases, AgentUpdateDesk, AgentUpdateRunner};
use application::shared::ports::PortError;
use infrastructure::agent::SearchPathResolver;
use infrastructure::agent_update::{
    InMemoryAgentUpdateDesk, ProcessAgentUpdateRunner, PublishedAgentReleases,
};

use super::Runtime;
use super::foundation::Foundation;

/// What asks for newer versions, and what installs them.
pub(super) struct AgentUpdateAdapters {
    releases: Arc<dyn AgentReleases>,
    desk: Arc<dyn AgentUpdateDesk>,
    runner: Arc<dyn AgentUpdateRunner>,
}

impl AgentUpdateAdapters {
    pub(super) fn wire(base: &Foundation) -> Result<Self, PortError> {
        Ok(Self {
            releases: Arc::new(PublishedAgentReleases::new(Arc::clone(&base.clock))?),
            desk: Arc::new(InMemoryAgentUpdateDesk::default()),
            runner: Arc::new(ProcessAgentUpdateRunner::new(Arc::new(SearchPathResolver::new()))),
        })
    }
}

impl Runtime {
    /// The updates of the agent CLIs.
    #[must_use]
    pub fn agent_updates(&self) -> AgentUpdatePorts<'_> {
        AgentUpdatePorts {
            registry: self.agents(),
            installed: self.agent_store(),
            releases: self.agent_updates.releases.as_ref(),
            desk: self.agent_updates.desk.as_ref(),
            runner: self.agent_updates.runner.as_ref(),
            projects: self.projects(),
            runs: self.agent_run_registry(),
        }
    }
}
