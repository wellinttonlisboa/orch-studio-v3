//! [`VerificationRunId`] value object.

use super::error::VerificationError;

/// Stable identifier for a verification gate run.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct VerificationRunId(String);

impl VerificationRunId {
    /// Validates and constructs an id.
    pub fn new(raw: impl Into<String>) -> Result<Self, VerificationError> {
        let value = raw.into();
        if value.trim().is_empty() || value.len() > 64 {
            return Err(VerificationError::InvalidRunId(value));
        }
        Ok(Self(value))
    }

    /// Stable wire token for APIs and persistence.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}
