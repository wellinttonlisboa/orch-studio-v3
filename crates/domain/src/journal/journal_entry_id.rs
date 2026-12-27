//! [`JournalEntryId`].

use super::error::JournalError;

/// Stable journal row identifier.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct JournalEntryId(String);

impl JournalEntryId {
    /// Validates an id token.
    pub fn new(raw: String) -> Result<Self, JournalError> {
        let trimmed = raw.trim();
        if trimmed.is_empty()
            || trimmed.len() > 128
            || !trimmed.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
        {
            return Err(JournalError::InvalidEntryId(raw));
        }
        Ok(Self(trimmed.to_owned()))
    }

    /// Wire form.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}
