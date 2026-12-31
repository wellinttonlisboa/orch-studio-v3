//! [`Terminals`].

use async_trait::async_trait;
use domain::{OpenTerminal, TerminalAction, TerminalPlace, TerminalSession, TerminalSessionId};

use super::TerminalFeed;
use crate::shared::ports::PortError;

/// Terminals of this computer. They live as long as the app.
#[async_trait]
pub trait Terminals: Send + Sync {
    /// Opens the shell of the person in a folder, or in their home folder.
    /// Read-only additional roots are mounted beside the worktree when the card has them.
    async fn open(
        &self,
        place: TerminalPlace,
        folder: Option<&str>,
        action: Option<TerminalAction>,
        read_only_roots: &[String],
    ) -> Result<TerminalSession, PortError>;

    /// The ones that nobody closed, oldest first, also when their shell ended.
    async fn list(&self) -> Result<Vec<OpenTerminal>, PortError>;

    /// Types into one.
    async fn write(&self, id: &TerminalSessionId, data: &[u8]) -> Result<(), PortError>;

    /// Changes the size of one.
    async fn resize(&self, id: &TerminalSessionId, rows: u16, cols: u16) -> Result<(), PortError>;

    /// Stops what works in one, and forgets it. One that is gone is no error.
    async fn close(&self, id: &TerminalSessionId) -> Result<(), PortError>;

    /// What one wrote, and what comes next.
    async fn follow(&self, id: &TerminalSessionId) -> Result<TerminalFeed, PortError>;
}
