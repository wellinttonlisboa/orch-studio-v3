//! Get terminal session output.

use orch_domain::TerminalSession;

/// Found session.
pub struct GetTerminalSessionOutput {
    /// Session aggregate.
    pub session: TerminalSession,
}
