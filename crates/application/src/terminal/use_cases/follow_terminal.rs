//! Follows a terminal.

use domain::TerminalSessionId;

use crate::shared::ports::PortError;
use crate::terminal::ports::{TerminalFeed, Terminals};

/// Gives what a terminal wrote, and what comes next.
pub struct FollowTerminalHandler<'a> {
    terminals: &'a dyn Terminals,
}

impl<'a> FollowTerminalHandler<'a> {
    #[must_use]
    pub const fn new(terminals: &'a dyn Terminals) -> Self {
        Self { terminals }
    }

    pub async fn handle(&self, id: String) -> Result<TerminalFeed, PortError> {
        let id = TerminalSessionId::new(id).map_err(PortError::rejected)?;
        self.terminals.follow(&id).await
    }
}
