//! [`AskAgentUpdateHandler`].

use domain::AgentUpdate;

use crate::agent_update::AgentUpdatePorts;
use crate::agent_update::installed_agent::InstalledAgent;
use crate::shared::ports::PortError;

/// Puts the update of a CLI in line. It begins when nobody works with it.
pub struct AskAgentUpdateHandler<'a> {
    ports: AgentUpdatePorts<'a>,
}

impl<'a> AskAgentUpdateHandler<'a> {
    /// Creates the handler.
    #[must_use]
    pub const fn new(ports: AgentUpdatePorts<'a>) -> Self {
        Self { ports }
    }

    /// Runs the use case. Asking twice is the same as once.
    pub async fn handle(&self, kind: &str) -> Result<(), PortError> {
        let snapshot = self.ports.installed.list_installed().await?;
        let agents = InstalledAgent::all(&snapshot, self.ports.registry);
        let Some(agent) = agents.iter().find(|own| own.kind == kind) else {
            return Err(PortError::missing("agent.not_installed", kind));
        };
        if agent.command().is_none() {
            return Err(PortError::invalid("agent_update.only_by_hand", ""));
        }
        if self.ports.desk.get(kind).is_none_or(|own| !own.is_open()) {
            self.ports.desk.put(kind, AgentUpdate::asked());
        }
        Ok(())
    }
}
