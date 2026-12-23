//! [`TerminalSessionId`] value object.

use super::error::TerminalError;

/// Identifier of an interactive PTY session.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct TerminalSessionId(String);

impl TerminalSessionId {
    /// Validates and constructs a session id.
    pub fn new(raw: impl Into<String>) -> Result<Self, TerminalError> {
        let value = raw.into();
        if value.is_empty() {
            return Err(TerminalError::InvalidSessionId(value));
        }
        let valid = value.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_');
        if !valid {
            return Err(TerminalError::InvalidSessionId(value));
        }
        Ok(Self(value))
    }

    /// Borrow the slug.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}
