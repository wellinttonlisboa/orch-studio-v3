//! [`CardId`] value object.

use super::error::BoardError;

/// Identifier of a card on a project board.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct CardId(String);

impl CardId {
    /// Validates and constructs a card id.
    pub fn new(raw: impl Into<String>) -> Result<Self, BoardError> {
        let value = raw.into();
        if value.is_empty() {
            return Err(BoardError::InvalidCardId(value));
        }
        let valid = value.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_');
        if !valid {
            return Err(BoardError::InvalidCardId(value));
        }
        Ok(Self(value))
    }

    /// Borrow the slug.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}
