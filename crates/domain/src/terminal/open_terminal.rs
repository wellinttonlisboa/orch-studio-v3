//! [`OpenTerminal`].

use super::{TerminalSession, TerminalState};

/// A terminal, and what happens in it now.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OpenTerminal {
    /// The terminal.
    pub session: TerminalSession,
    /// What happens in it.
    pub state: TerminalState,
}
