//! [`DisplayName`] value object.

use super::error::ProjectError;

/// Human-readable project label.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DisplayName(String);

impl DisplayName {
    /// Constructs a non-empty display name.
    pub fn new(raw: impl Into<String>) -> Result<Self, ProjectError> {
        let value = raw.into();
        if value.trim().is_empty() {
            return Err(ProjectError::InvalidDisplayName(value));
        }
        Ok(Self(value))
    }

    /// Borrow the label.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}
