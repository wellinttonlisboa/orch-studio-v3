//! List terminal sessions output.

use orch_domain::TerminalSession;

/// All known terminal sessions.
pub struct ListTerminalSessionsOutput {
    /// Sessions newest first.
    pub sessions: Vec<TerminalSession>,
}
