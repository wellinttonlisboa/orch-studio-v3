//! [`VerificationGateId`] value object.

use super::error::VerificationError;

/// Stable identifier for a configured verification gate.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct VerificationGateId(String);

impl VerificationGateId {
    /// Validates and constructs an id.
    pub fn new(raw: impl Into<String>) -> Result<Self, VerificationError> {
        let value = raw.into();
        if value.trim().is_empty() || value.len() > 64 {
            return Err(VerificationError::InvalidGateId(value));
        }
        Ok(Self(value))
    }

    /// Stable wire token for APIs and persistence.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}
