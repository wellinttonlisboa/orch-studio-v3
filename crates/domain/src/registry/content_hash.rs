//! [`ContentHash`].

use super::registry_error::RegistryError;

/// SHA-256 hex digest of executable content. Trust is keyed by this hash.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ContentHash(String);

impl ContentHash {
    /// Validates a 64-character hex digest.
    pub fn new(raw: impl Into<String>) -> Result<Self, RegistryError> {
        let value = raw.into();
        let trimmed = value.trim().to_ascii_lowercase();
        if trimmed.len() != 64 || !trimmed.chars().all(|c| c.is_ascii_hexdigit()) {
            return Err(RegistryError::InvalidHash(value));
        }
        Ok(Self(trimmed))
    }

    /// Borrow the digest.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// Key stored in [`crate`] callers of TrustedCommands.
    #[must_use]
    pub fn trust_key(&self) -> String {
        format!("registry-exec:{}", self.0)
    }
}
