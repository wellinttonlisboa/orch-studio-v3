//! [`CardLabelId`] value object.

use super::error::BoardError;

/// Stable identifier for a label within a group.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct CardLabelId(String);

impl CardLabelId {
    /// Validates and constructs an id.
    pub fn new(raw: impl Into<String>) -> Result<Self, BoardError> {
        let value = raw.into();
        if value.trim().is_empty() || value.len() > 64 {
            return Err(BoardError::InvalidCardLabelId(value));
        }
        Ok(Self(value))
    }

    /// Stable wire token.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}
