//! [`SessionInputMode`] — steer vs queue while agent runs.

/// How follow-up user input is delivered during an active run.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SessionInputMode {
    /// Inject into the running turn (steer).
    #[default]
    Steer,
    /// Queue until the current turn completes.
    Queue,
}

impl SessionInputMode {
    /// Parses persisted token.
    pub fn from_str_token(raw: &str) -> Option<Self> {
        match raw {
            "steer" => Some(Self::Steer),
            "queue" => Some(Self::Queue),
            _ => None,
        }
    }

    /// Persistence / API token.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Steer => "steer",
            Self::Queue => "queue",
        }
    }
}
