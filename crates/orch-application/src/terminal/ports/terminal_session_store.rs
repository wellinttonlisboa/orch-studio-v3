//! [`TerminalSessionStore`] outbound port.

use async_trait::async_trait;
use orch_domain::{TerminalSession, TerminalSessionId};

use crate::shared::ports::PortError;

/// In-memory or persisted terminal session metadata.
#[async_trait]
pub trait TerminalSessionStore: Send + Sync {
    /// Inserts or replaces a session row.
    async fn save(&self, session: &TerminalSession) -> Result<(), PortError>;

    /// Returns a session when present.
    async fn get(&self, id: &TerminalSessionId) -> Result<Option<TerminalSession>, PortError>;

    /// Lists sessions newest first.
    async fn list(&self) -> Result<Vec<TerminalSession>, PortError>;

    /// Updates an existing session.
    async fn update(&self, session: &TerminalSession) -> Result<(), PortError>;
}
