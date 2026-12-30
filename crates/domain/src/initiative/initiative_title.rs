//! [`InitiativeTitle`].

use super::initiative_error::InitiativeError;

/// Title of an initiative, taken from the first line of the request.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InitiativeTitle(String);

impl InitiativeTitle {
    /// Trims and rejects an empty title.
    pub fn new(raw: impl Into<String>) -> Result<Self, InitiativeError> {
        let value = raw.into().trim().chars().take(120).collect::<String>();
        if value.is_empty() {
            return Err(InitiativeError::InvalidTitle);
        }
        Ok(Self(value))
    }

    /// First line of a prompt, or the whole prompt when it has no break.
    pub fn from_prompt(prompt: &str) -> Result<Self, InitiativeError> {
        Self::new(prompt.lines().next().unwrap_or(prompt))
    }

    /// Borrow the title.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}
