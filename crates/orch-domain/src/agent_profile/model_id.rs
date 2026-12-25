//! [`ModelId`] provider-specific model identifier.

use super::error::AgentProfileError;

const MAX_LEN: usize = 128;

/// Non-empty model identifier from a provider catalog.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct ModelId(String);

impl ModelId {
    /// Validates model id token.
    pub fn new(raw: impl Into<String>) -> Result<Self, AgentProfileError> {
        let value = raw.into();
        let trimmed = value.trim();
        if trimmed.is_empty() || trimmed.len() > MAX_LEN {
            return Err(AgentProfileError::InvalidModelId(value));
        }
        Ok(Self(trimmed.to_owned()))
    }

    /// Borrow model id.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}
