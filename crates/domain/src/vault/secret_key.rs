//! [`SecretKey`] validated identifier for vault entries.

use super::error::SecretVaultError;

/// Uppercase identifier such as `OPENAI_API_KEY`.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct SecretKey(String);

impl SecretKey {
    /// Validates `SCREAMING_SNAKE_CASE` keys.
    pub fn new(raw: impl Into<String>) -> Result<Self, SecretVaultError> {
        let value = raw.into();
        if value.is_empty() || value.len() > 128 {
            return Err(SecretVaultError::InvalidKey(value));
        }
        let ok =
            value.chars().all(|ch| ch.is_ascii_uppercase() || ch.is_ascii_digit() || ch == '_');
        if !ok {
            return Err(SecretVaultError::InvalidKey(value));
        }
        Ok(Self(value))
    }

    /// Stable key string.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}
