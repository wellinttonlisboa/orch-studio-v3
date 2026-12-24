//! [`ListTerminalSessionsHandler`].

use super::output::ListTerminalSessionsOutput;
use super::query::ListTerminalSessionsQuery;
use crate::shared::ports::PortError;
use crate::terminal::ports::TerminalSessionStore;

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
