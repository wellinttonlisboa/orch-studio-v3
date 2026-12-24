//! [`CardSize`] — delivery scope for flow tracks.

/// Relative size of a card; controls which phases are active.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum CardSize {
    /// Minimal path (skips analysis and test design).
    Small,
    /// Standard path (default).
    #[default]
    Medium,
    /// Full ten-phase pipeline.
    Large,
}

impl CardSize {
    /// Stable API token.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Small => "small",
            Self::Medium => "medium",
            Self::Large => "large",
        }
    }

    /// Parses a stable API token.
    pub fn from_str_token(raw: &str) -> Option<Self> {
        match raw {
            "small" => Some(Self::Small),
            "medium" => Some(Self::Medium),
            "large" => Some(Self::Large),
            _ => None,
        }
    }
}
