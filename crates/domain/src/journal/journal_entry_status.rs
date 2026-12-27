//! [`JournalEntryStatus`].

/// Outcome for a journal row.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum JournalEntryStatus {
    /// Completed successfully.
    Success,
    /// Failed.
    Error,
    /// Still in progress.
    Running,
}

impl JournalEntryStatus {
    /// Stable wire token.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Success => "success",
            Self::Error => "error",
            Self::Running => "running",
        }
    }

    /// Parses a token.
    pub fn parse(raw: &str) -> Option<Self> {
        match raw {
            "success" => Some(Self::Success),
            "error" => Some(Self::Error),
            "running" => Some(Self::Running),
            _ => None,
        }
    }
}
