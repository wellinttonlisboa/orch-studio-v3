//! [`RegistryUrl`].

use super::registry_error::RegistryError;

/// Git remote of a registry. Local paths are allowed so tests can use bare repositories.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct RegistryUrl(String);

impl RegistryUrl {
    /// Validates a non-empty URL or local path without `..`.
    pub fn new(raw: impl Into<String>) -> Result<Self, RegistryError> {
        let value = raw.into();
        let trimmed = value.trim();
        if trimmed.is_empty() || trimmed.contains("..") || trimmed.contains('\0') {
            return Err(RegistryError::InvalidUrl(value));
        }
        Ok(Self(trimmed.to_owned()))
    }

    /// Borrow the URL text.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// Host and path without the scheme, for the registry card.
    #[must_use]
    pub fn display_host(&self) -> String {
        self.0
            .trim_start_matches("https://")
            .trim_start_matches("http://")
            .trim_start_matches("file://")
            .trim_end_matches(".git")
            .to_owned()
    }
}
