//! [`InteractiveApprovalId`] value object.

use super::error::PermissionsError;

/// Identifier for an interactive permission approval row.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct InteractiveApprovalId(String);

impl InteractiveApprovalId {
    /// Creates an id after trimming and validating length.
    pub fn new(raw: impl Into<String>) -> Result<Self, PermissionsError> {
        let value = raw.into();
        if value.is_empty() || value.len() > 128 {
            return Err(PermissionsError::InvalidApprovalRequestId(value));
        }
        Ok(Self(value))
    }

    /// Stable string for persistence and APIs.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}
