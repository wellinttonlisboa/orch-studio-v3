//! [`ProjectActionId`].

use super::ProjectActionError;

const MAX_LENGTH: usize = 64;

/// Id of an action, the same for the whole team when it is of the team.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct ProjectActionId(String);

impl ProjectActionId {
    /// Checks an id.
    pub fn new(raw: impl Into<String>) -> Result<Self, ProjectActionError> {
        let value = raw.into();
        if value.trim().is_empty() || value.len() > MAX_LENGTH {
            return Err(ProjectActionError::InvalidId(value));
        }
        Ok(Self(value))
    }

    /// Its text.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}
