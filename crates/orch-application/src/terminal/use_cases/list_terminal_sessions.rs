//! List terminal sessions use case.

use crate::shared::ports::PortError;
use crate::terminal::ports::TerminalSessionStore;
use orch_domain::TerminalSession;

/// Lists all active terminal sessions.
pub struct ListTerminalSessionsQuery;

/// All known terminal sessions.
pub struct ListTerminalSessionsOutput {
    /// Sessions newest first.
    pub sessions: Vec<TerminalSession>,
}

/// Returns all terminal session metadata.
pub struct ListTerminalSessionsHandler<'a> {
    store: &'a dyn TerminalSessionStore,
}

impl<'a> ListTerminalSessionsHandler<'a> {
    #[must_use]
    pub const fn new(store: &'a dyn TerminalSessionStore) -> Self {
        Self { store }
    }

    pub async fn handle(
        &self,
        _query: ListTerminalSessionsQuery,
    ) -> Result<ListTerminalSessionsOutput, PortError> {
        let sessions = self.store.list().await?;
        Ok(ListTerminalSessionsOutput { sessions })
    }
}
