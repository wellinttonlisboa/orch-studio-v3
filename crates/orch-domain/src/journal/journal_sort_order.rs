//! [`JournalSortOrder`] for list queries.

/// Sorting strategy for journal lists.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum JournalSortOrder {
    /// Newest first.
    #[default]
    Recent,
    /// Oldest first.
    Oldest,
    /// Longest duration first.
    Duration,
    /// Highest cost first.
    Cost,
}

impl JournalSortOrder {
    /// Stable wire token.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Recent => "recent",
            Self::Oldest => "oldest",
            Self::Duration => "duration",
            Self::Cost => "cost",
        }
    }

    /// Parses a token.
    pub fn parse(raw: &str) -> Option<Self> {
        match raw {
            "recent" => Some(Self::Recent),
            "oldest" => Some(Self::Oldest),
            "duration" => Some(Self::Duration),
            "cost" => Some(Self::Cost),
            _ => None,
        }
    }
}
