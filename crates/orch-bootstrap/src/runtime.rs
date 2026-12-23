//! Shared runtime handle.

use std::sync::Arc;

use orch_application::agent::ports::AgentRegistry;
use orch_application::project::ports::ProjectRepository;
use orch_application::shared::ports::{Clock, PortError};
use orch_infrastructure::agent::BuiltinAgentRegistry;
use orch_infrastructure::project::persistence::{FileProjectRepository, ensure_config_dir};
use orch_infrastructure::system::SystemClock;

/// DI-assembled dependencies for adapters and binaries.
pub struct OrchRuntime {
    agents: Arc<dyn AgentRegistry>,
    projects: Arc<dyn ProjectRepository>,
    clock: Arc<dyn Clock>,
}

impl OrchRuntime {
    /// Production bootstrap.
    pub async fn bootstrap() -> Result<Self, PortError> {
        let file_repo = FileProjectRepository::default_config();
        ensure_config_dir(file_repo.config_dir()).await?;
        Ok(Self {
            agents: Arc::new(BuiltinAgentRegistry::new()),
            projects: Arc::new(file_repo),
            clock: Arc::new(SystemClock),
        })
    }

    /// Agent registry port.
    #[must_use]
    pub fn agents(&self) -> &dyn AgentRegistry {
        self.agents.as_ref()
    }

    /// Project repository port.
    #[must_use]
    pub fn projects(&self) -> &dyn ProjectRepository {
        self.projects.as_ref()
    }

    /// Clock port.
    #[must_use]
    pub fn clock(&self) -> &dyn Clock {
        self.clock.as_ref()
    }
}
