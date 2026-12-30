//! [`RegistryRef`].

use super::registry_error::RegistryError;

/// Tag or branch that a registry follows.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct RegistryRef(String);

impl RegistryRef {
    /// Validates a non-empty ref without path traversal.
    pub fn new(raw: impl Into<String>) -> Result<Self, RegistryError> {
        let value = raw.into();
        let trimmed = value.trim();
        if trimmed.is_empty()
            || trimmed.contains("..")
            || trimmed.contains('\0')
            || trimmed.starts_with('/')
        {
            return Err(RegistryError::InvalidRef(value));
        }
        Ok(Self(trimmed.to_owned()))
    }

    /// Borrow the ref text.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// Whether the ref looks like a version tag (`v1.4.0` or `1.4.0`).
    #[must_use]
    pub fn is_tag(&self) -> bool {
        let body = self.0.strip_prefix('v').unwrap_or(&self.0);
        body.chars().next().is_some_and(|c| c.is_ascii_digit()) && body.contains('.')
    }
}
