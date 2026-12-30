//! [`CommitSha`].

use super::registry_error::RegistryError;

/// Git commit that a lockfile or pin names.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct CommitSha(String);

impl CommitSha {
    /// Validates a hex SHA of 7 to 40 characters and stores it in lowercase.
    pub fn new(raw: impl Into<String>) -> Result<Self, RegistryError> {
        let value = raw.into();
        let trimmed = value.trim().to_ascii_lowercase();
        if trimmed.len() < 7
            || trimmed.len() > 40
            || !trimmed.chars().all(|c| c.is_ascii_hexdigit())
        {
            return Err(RegistryError::InvalidSha(value));
        }
        Ok(Self(trimmed))
    }

    /// Full or abbreviated SHA.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// First seven characters, as the UI shows them.
    #[must_use]
    pub fn short(&self) -> &str {
        self.0.get(..7).unwrap_or(&self.0)
    }
}
