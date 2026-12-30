//! [`RegistryId`].

use super::registry_error::RegistryError;

/// Stable id of a configured registry on this machine.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct RegistryId(String);

impl RegistryId {
    /// Validates a non-empty id of letters, digits, `_` and `-`.
    pub fn new(raw: impl Into<String>) -> Result<Self, RegistryError> {
        let value = raw.into();
        if value.is_empty()
            || value.len() > 64
            || !value.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
        {
            return Err(RegistryError::InvalidId(value));
        }
        Ok(Self(value))
    }

    /// Builds an id from a layer and a short slug of the URL.
    pub fn from_layer_and_url(layer: &str, url: &str) -> Result<Self, RegistryError> {
        let slug: String = url
            .chars()
            .map(|c| if c.is_ascii_alphanumeric() { c.to_ascii_lowercase() } else { '-' })
            .collect::<String>()
            .split('-')
            .filter(|part| !part.is_empty())
            .take(6)
            .collect::<Vec<_>>()
            .join("-");
        Self::new(format!("{layer}-{slug}"))
    }

    /// Borrow the id text.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}
