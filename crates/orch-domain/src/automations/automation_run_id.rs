//! [`AutomationRunId`].

use super::automation_error::AutomationError;

/// Stable id for an automation run history row.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct AutomationRunId(String);

impl AutomationRunId {
    /// Validates and constructs an id.
    pub fn new(raw: impl Into<String>) -> Result<Self, AutomationError> {
        let value = raw.into();
        if value.trim().is_empty() || value.len() > 96 {
            return Err(AutomationError::InvalidId(value));
        }
        Ok(Self(value))
    }

    /// Wire / persistence token.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}
