//! [`GetTerminalSessionHandler`].

use orch_domain::TerminalSessionId;

use super::output::GetTerminalSessionOutput;
use super::query::GetTerminalSessionQuery;
use crate::shared::ports::PortError;
use crate::terminal::ports::TerminalSessionStore;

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
        let id = TerminalSessionId::new(query.session_id)
            .map_err(|e| PortError::Validation(e.to_string()))?;
        let session = self
            .store
            .get(&id)
            .await?
            .ok_or_else(|| PortError::NotFound("terminal session not found".into()))?;
        Ok(GetTerminalSessionOutput { session })
    }
}
