//! [`GiveUpAgentUpdateHandler`].

use domain::AgentUpdateState;

use crate::agent_update::ports::AgentUpdateDesk;
use crate::shared::ports::PortError;

/// Takes out of the line an update that did not begin, or puts away one that failed.
pub struct GiveUpAgentUpdateHandler<'a> {
    desk: &'a dyn AgentUpdateDesk,
}

impl<'a> GiveUpAgentUpdateHandler<'a> {
    /// Creates the handler.
    #[must_use]
    pub const fn new(desk: &'a dyn AgentUpdateDesk) -> Self {
        Self { desk }
    }

    /// Runs the use case. One in the middle would leave the CLI broken, so it goes on.
    pub fn handle(&self, kind: &str) -> Result<(), PortError> {
        let update = self.desk.get(kind);
        if update.is_some_and(|own| *own.state() == AgentUpdateState::Running) {
            return Err(PortError::invalid("agent_update.already_running", ""));
        }
        self.desk.remove(kind);
        Ok(())
    }
}
