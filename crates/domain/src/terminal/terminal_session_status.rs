//! [`TerminalSessionStatus`] lifecycle.

/// PTY process lifecycle.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TerminalSessionStatus {
    /// Child process is running.
    Running,
    /// Child exited with a code.
    Exited {
        /// Process exit code when known.
        code: i32,
    },
    /// Spawn or runtime failure.
    Error,
}

impl TerminalSessionStatus {
    /// Stable primary token for APIs.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Running => "running",
            Self::Exited { .. } => "exited",
            Self::Error => "error",
        }
    }

    /// Exit code when status is exited.
    #[must_use]
    pub const fn exit_code(self) -> Option<i32> {
        match self {
            Self::Exited { code } => Some(code),
            Self::Running | Self::Error => None,
        }
    }
}
