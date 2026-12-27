//! [`StageHookId`] value object.

use super::error::StageHookError;

/// Stable identifier for a configured stage hook.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct StageHookId(String);

impl StageHookId {
    /// Validates and constructs an id.
    pub fn new(raw: impl Into<String>) -> Result<Self, StageHookError> {
        let value = raw.into();
        if value.trim().is_empty() || value.len() > 64 {
            return Err(StageHookError::InvalidHookId(value));
        }
        Ok(Self(value))
    }

    /// Stable wire token for APIs and persistence.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}
