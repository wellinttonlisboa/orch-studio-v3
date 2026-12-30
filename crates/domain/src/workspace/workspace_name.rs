//! [`WorkspaceName`].

use super::workspace_error::WorkspaceError;

/// Display name of a workspace.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct WorkspaceName(String);

impl WorkspaceName {
    /// Trims and rejects an empty name.
    pub fn new(raw: impl Into<String>) -> Result<Self, WorkspaceError> {
        let value = raw.into().trim().to_owned();
        if value.is_empty() || value.len() > 80 {
            return Err(WorkspaceError::InvalidName);
        }
        Ok(Self(value))
    }

    /// Borrow the name.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}
