//! [`CardStageProgress`].

/// How far one stage of a card is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum CardStageProgress {
    /// Stage finished.
    Completed,
    /// The card is here.
    Active,
    /// The card is here and waits for a person.
    Blocked,
    /// Not started yet.
    Pending,
}

impl CardStageProgress {
    /// Stable API token.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Completed => "completed",
            Self::Active => "active",
            Self::Blocked => "blocked",
            Self::Pending => "pending",
        }
    }
}
