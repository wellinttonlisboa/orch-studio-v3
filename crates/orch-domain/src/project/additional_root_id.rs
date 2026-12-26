//! [`AdditionalRootId`] identifier.

use super::error::ProjectError;

/// Stable id for an additional workspace root.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct AdditionalRootId(String);

impl AdditionalRootId {
    /// Creates a non-empty root id.
    pub fn new(raw: impl Into<String>) -> Result<Self, ProjectError> {
        let value = raw.into();
        if value.trim().is_empty() {
            return Err(ProjectError::InvalidWorkspacePath(
                "additional root id is empty".to_owned(),
            ));
        }
        Ok(Self(value))
    }

    #[must_use]
    /// `as_str` accessor.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}
