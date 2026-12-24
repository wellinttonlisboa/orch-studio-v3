//! [`TerminalSessionTitle`].

use super::error::TerminalError;

/// Human-readable tab label.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TerminalSessionTitle(String);

impl TerminalSessionTitle {
    /// Validates and stores a title.
    pub fn new(raw: String) -> Result<Self, TerminalError> {
        let trimmed = raw.trim();
        if trimmed.is_empty() || trimmed.len() > 120 {
            return Err(TerminalError::InvalidSessionTitle);
        }
        Ok(Self(trimmed.to_owned()))
    }

    /// Display text.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}
