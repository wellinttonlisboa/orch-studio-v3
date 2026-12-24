//! [`JournalSource`].

/// Origin channel for a journal row.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum JournalSource {
    /// Terminal command or launch.
    Terminal,
    /// Automated activity.
    Activity,
    /// Recorded decision.
    Decision,
}

impl JournalSource {
    /// Stable wire token.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Terminal => "terminal",
            Self::Activity => "activity",
            Self::Decision => "decision",
        }
    }

    /// Parses a token.
    pub fn parse(raw: &str) -> Option<Self> {
        match raw {
            "terminal" => Some(Self::Terminal),
            "activity" => Some(Self::Activity),
            "decision" => Some(Self::Decision),
            _ => None,
        }
    }
}
