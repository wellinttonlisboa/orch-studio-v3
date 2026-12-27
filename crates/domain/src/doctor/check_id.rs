//! [`CheckId`] stable probe identifier.

use super::error::DoctorError;

/// Stable slug identifying one doctor check kind.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct CheckId(String);

impl CheckId {
    /// Validates and constructs a check id.
    pub fn new(raw: impl Into<String>) -> Result<Self, DoctorError> {
        let value = raw.into();
        if value.is_empty() {
            return Err(DoctorError::InvalidCheckId(value));
        }
        let valid = value.chars().all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-');
        if !valid {
            return Err(DoctorError::InvalidCheckId(value));
        }
        Ok(Self(value))
    }

    /// Borrow the slug.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}
