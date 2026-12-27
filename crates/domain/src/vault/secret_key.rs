//! [`SecretKey`] validated identifier for vault entries.

use std::fmt::Write as _;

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

    /// Names the key given for an address, and only for it: two addresses never share a name.
    pub fn for_address(prefix: &str, address: &str) -> Result<Self, SecretVaultError> {
        let mut key = prefix.to_owned();
        for byte in address.bytes() {
            if byte.is_ascii_lowercase() || byte.is_ascii_digit() {
                key.push(char::from(byte.to_ascii_uppercase()));
            } else {
                // Writing to a text cannot fail.
                let _ = write!(key, "_{byte:02X}");
            }
        }
        Self::new(key)
    }

    /// Stable key string.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}
