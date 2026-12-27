//! Get terminal session use case.

use crate::shared::ports::PortError;
use crate::terminal::ports::TerminalSessionStore;
use orch_domain::{TerminalSession, TerminalSessionId};

/// Loads one session by id.
pub struct GetTerminalSessionQuery {
    /// Session id token.
    pub session_id: String,
}

/// Found session.
pub struct GetTerminalSessionOutput {
    /// Session aggregate.
    pub session: TerminalSession,
}

/// Fetches terminal session metadata.
pub struct GetTerminalSessionHandler<'a> {
    store: &'a dyn TerminalSessionStore,
}

impl<'a> GetTerminalSessionHandler<'a> {
    #[must_use]
    pub const fn new(store: &'a dyn TerminalSessionStore) -> Self {
        Self { store }
    }

    pub async fn handle(
        &self,
        query: GetTerminalSessionQuery,
    ) -> Result<GetTerminalSessionOutput, PortError> {
        let id = TerminalSessionId::new(query.session_id).map_err(PortError::rejected)?;
        let session = self
            .store
            .get(&id)
            .await?
            .ok_or_else(|| PortError::missing("terminal.not_found", ""))?;
        Ok(GetTerminalSessionOutput { session })
    }
}
