//! [`SessionMetricId`] identifier.

use super::error::QualityError;

/// Collision-resistant session metric row id.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct SessionMetricId(String);

impl SessionMetricId {
    /// Validates identifier characters.
    pub fn new(raw: impl Into<String>) -> Result<Self, QualityError> {
        let raw = raw.into();
        if raw.trim().is_empty() {
            return Err(QualityError::InvalidMetricId(raw));
        }
        let valid = raw.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_');
        if !valid {
            return Err(QualityError::InvalidMetricId(raw));
        }
        Ok(Self(raw))
    }

    /// Metric id token.
    #[must_use]
    /// Returns `as_str`.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}
