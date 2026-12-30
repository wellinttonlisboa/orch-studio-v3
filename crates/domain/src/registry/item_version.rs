//! [`ItemVersion`].

use super::registry_error::RegistryError;

/// Version declared by an item.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ItemVersion(String);

impl ItemVersion {
    /// Validates a non-empty version.
    pub fn new(raw: impl Into<String>) -> Result<Self, RegistryError> {
        let value = raw.into();
        let trimmed = value.trim();
        if trimmed.is_empty() || trimmed.len() > 32 {
            return Err(RegistryError::InvalidVersion(value));
        }
        Ok(Self(trimmed.to_owned()))
    }

    /// Borrow the version text.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}
