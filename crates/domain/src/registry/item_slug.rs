//! [`ItemSlug`].

use super::registry_error::RegistryError;

const MAX_LEN: usize = 64;

/// Kebab-case slug that resolution uses as the identity of an item.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ItemSlug(String);

impl ItemSlug {
    /// Validates kebab-case slug rules.
    pub fn new(raw: impl Into<String>) -> Result<Self, RegistryError> {
        let value = raw.into();
        if value.is_empty() || value.len() > MAX_LEN {
            return Err(RegistryError::InvalidSlug(value));
        }
        if value.contains("..") || value.contains('/') || value.contains('\\') {
            return Err(RegistryError::InvalidSlug(value));
        }
        let mut parts = value.split('-');
        let Some(first) = parts.next() else {
            return Err(RegistryError::InvalidSlug(value));
        };
        if first.is_empty() || !first.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit())
        {
            return Err(RegistryError::InvalidSlug(value));
        }
        for part in parts {
            if part.is_empty()
                || !part.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit())
            {
                return Err(RegistryError::InvalidSlug(value));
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
