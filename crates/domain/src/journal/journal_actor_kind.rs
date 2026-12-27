//! [`JournalActorKind`].

/// Who performed the recorded action.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum JournalActorKind {
    /// Human operator.
    User,
    /// Automated agent.
    Agent,
}

impl JournalActorKind {
    /// Stable wire token.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::User => "user",
            Self::Agent => "agent",
        }
    }

    /// Parses a token.
    pub fn parse(raw: &str) -> Option<Self> {
        match raw {
            "user" => Some(Self::User),
            "agent" => Some(Self::Agent),
            _ => None,
        }
    }
}
