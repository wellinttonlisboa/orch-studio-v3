//! Response payload.

use orch_domain::TerminalSession;

/// Started session metadata.
pub struct StartTerminalSessionOutput {
    pub session: TerminalSession,
}
