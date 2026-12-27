//! [`AgentProfileId`] stable identifier.

use super::error::AgentProfileError;

const MAX_LEN: usize = 128;

/// Validated agent profile primary key (opaque string).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct AgentProfileId(String);

impl AgentProfileId {
    /// Validates id characters and length.
    pub fn new(raw: impl Into<String>) -> Result<Self, AgentProfileError> {
        let value = raw.into();
        if value.is_empty() || value.len() > MAX_LEN {
            return Err(AgentProfileError::InvalidId(value));
        }
        let valid =
            value.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, ':' | '-' | '_'));
        if !valid {
            return Err(AgentProfileError::InvalidId(value));
        }
        Ok(Self(value))
    }

    /// Borrow the id token.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}
