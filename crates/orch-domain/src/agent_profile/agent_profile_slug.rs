//! [`AgentProfileSlug`] kebab-case identifier.

use super::error::AgentProfileError;

const MAX_LEN: usize = 64;

/// Validated agent profile slug (used for overrides and URLs).
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct AgentProfileSlug(String);

impl AgentProfileSlug {
    /// Validates kebab-case slug rules.
    pub fn new(raw: impl Into<String>) -> Result<Self, AgentProfileError> {
        let value = raw.into();
        if value.is_empty() || value.len() > MAX_LEN {
            return Err(AgentProfileError::InvalidSlug(value));
        }
        if value.contains("..") || value.contains('/') || value.contains('\\') {
            return Err(AgentProfileError::InvalidSlug(value));
        }
        let mut parts = value.split('-');
        let Some(first) = parts.next() else {
            return Err(AgentProfileError::InvalidSlug(value));
        };
        if first.is_empty() || !first.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit())
        {
            return Err(AgentProfileError::InvalidSlug(value));
        }
        for part in parts {
            if part.is_empty()
                || !part.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit())
            {
                return Err(AgentProfileError::InvalidSlug(value));
            }
        }
        Ok(Self(value))
    }

    /// Borrow slug text.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}
