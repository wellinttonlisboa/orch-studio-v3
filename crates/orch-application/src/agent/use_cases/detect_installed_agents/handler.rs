//! [`DetectInstalledAgentsHandler`].

use orch_domain::DetectedAgent;

use super::output::DetectInstalledAgentsOutput;
use super::query::DetectInstalledAgentsQuery;
use crate::agent::ports::AgentRegistry;
use crate::shared::ports::PortError;

/// Runs detection across the registry.
pub struct DetectInstalledAgentsHandler<'a> {
    registry: &'a dyn AgentRegistry,
}

impl<'a> DetectInstalledAgentsHandler<'a> {
    /// Creates the handler.
    #[must_use]
    pub const fn new(registry: &'a dyn AgentRegistry) -> Self {
        Self { registry }
    }

    /// Executes detection for each provider.
    pub async fn handle(
        &self,
        _query: DetectInstalledAgentsQuery,
    ) -> Result<DetectInstalledAgentsOutput, PortError> {
        let mut agents: Vec<DetectedAgent> = Vec::with_capacity(self.registry.providers().len());
        for provider in self.registry.providers() {
            agents.push(provider.detect().await?);
        }
        agents.sort_by_key(|a| a.kind().ordinal());
        Ok(DetectInstalledAgentsOutput { agents })
    }
}
