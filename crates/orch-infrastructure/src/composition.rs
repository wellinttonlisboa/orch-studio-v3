//! Wires default adapters into a single runtime handle.

use std::sync::Arc;

use orch_application::ports::ProjectRepository;

use crate::agents::StaticAgentRegistry;
use crate::projects::{FileProjectRepository, ensure_config_dir};

/// Shared runtime dependencies for server, CLI, and desktop shell.
pub struct OrchRuntime {
    /// Agent detection registry.
    pub agents: Arc<StaticAgentRegistry>,
    /// Project persistence port.
    pub projects: Arc<dyn ProjectRepository>,
}

impl OrchRuntime {
    /// Builds the default production runtime.
    pub async fn bootstrap() -> Result<Self, orch_application::ports::PortError> {
        let repo = FileProjectRepository::default_config();
        ensure_config_dir(repo.config_dir()).await?;
        Ok(Self {
            agents: Arc::new(StaticAgentRegistry::with_builtin_adapters()),
            projects: Arc::new(repo),
        })
    }
}
