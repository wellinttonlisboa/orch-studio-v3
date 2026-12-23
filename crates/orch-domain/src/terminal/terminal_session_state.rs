//! [`TerminalSessionState`] lifecycle.

/// Whether a PTY session is active.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TerminalSessionState {
    /// Process is running.
    Running,
    /// Session ended.
    Stopped,
}

impl TerminalSessionState {
    /// Stable token.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Running => "running",
            Self::Stopped => "stopped",
        }
    }
}
