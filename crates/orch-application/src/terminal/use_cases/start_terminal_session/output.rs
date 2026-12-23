//! Response payload.

use orch_domain::TerminalSession;

/// Started session metadata.
/// Result payload.
pub struct StartTerminalSessionOutput {
    pub session: TerminalSession,
}
