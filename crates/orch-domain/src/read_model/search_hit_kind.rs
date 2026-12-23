//! [`SearchHitKind`] discriminant for workspace index rows.

use super::error::ReadModelError;

/// Category of a row in the derived SQLite workspace index.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SearchHitKind {
    /// Kanban card.
    Card,
    /// Sprint record.
    Sprint,
    /// Knowledge item (ADR, memory, or rule).
    Knowledge,
    /// Project skill definition.
    Skill,
}

impl SearchHitKind {
    /// Stable lowercase token stored in the index.
    #[must_use]
    pub const fn as_str(&self) -> &'static str {
        match self {
            Self::Card => "card",
            Self::Sprint => "sprint",
            Self::Knowledge => "knowledge",
            Self::Skill => "skill",
        }
    }

    /// Parses a persisted kind token.
    pub fn from_str_token(raw: &str) -> Result<Self, ReadModelError> {
        match raw {
            "card" => Ok(Self::Card),
            "sprint" => Ok(Self::Sprint),
            "knowledge" => Ok(Self::Knowledge),
            "skill" => Ok(Self::Skill),
            other => Err(ReadModelError::InvalidSearchHitKind(other.to_owned())),
        }
    }
}
