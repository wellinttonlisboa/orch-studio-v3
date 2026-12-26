//! [`McpProbeFailure`].

/// Why a server did not answer. The UI words each one from its code.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum McpProbeFailure {
    /// The server wants the person to sign in.
    NeedsSignIn,
    /// The program does not exist on this machine.
    CommandNotFound,
    /// No answer in time.
    TimedOut,
    /// The address does not answer, or the program ended.
    Unreachable,
    /// The server answered with an error.
    Rejected,
    /// The answer does not follow the protocol.
    InvalidReply,
}

impl McpProbeFailure {
    /// Every failure, for parsing and catalogs.
    pub const ALL: [Self; 6] = [
        Self::NeedsSignIn,
        Self::CommandNotFound,
        Self::TimedOut,
        Self::Unreachable,
        Self::Rejected,
        Self::InvalidReply,
    ];

    /// Stable, translatable code.
    #[must_use]
    pub const fn code(self) -> &'static str {
        match self {
            Self::NeedsSignIn => "needs_sign_in",
            Self::CommandNotFound => "command_not_found",
            Self::TimedOut => "timed_out",
            Self::Unreachable => "unreachable",
            Self::Rejected => "rejected",
            Self::InvalidReply => "invalid_reply",
        }
    }

    /// Parses a stored code.
    #[must_use]
    pub fn from_code(raw: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|failure| failure.code() == raw)
    }
}
