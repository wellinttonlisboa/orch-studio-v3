//! [`WorkspaceId`].

use super::workspace_error::WorkspaceError;

/// Stable id of a workspace that groups projects on this machine.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct WorkspaceId(String);

impl WorkspaceId {
    /// Validates a non-empty id of letters, digits, `_` and `-`.
    pub fn new(raw: impl Into<String>) -> Result<Self, WorkspaceError> {
        let value = raw.into();
        if value.is_empty()
            || value.len() > 64
            || !value.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
        {
            return Err(WorkspaceError::InvalidId(value));
        }
        Ok(Self(value))
    }

    /// Builds an id from a display name.
    pub fn from_name(name: &str) -> Result<Self, WorkspaceError> {
        let slug: String = name
            .chars()
            .map(|c| if c.is_ascii_alphanumeric() { c.to_ascii_lowercase() } else { '-' })
            .collect::<String>()
            .split('-')
            .filter(|part| !part.is_empty())
            .collect::<Vec<_>>()
            .join("-");
        Self::new(slug)
    }

    /// Borrow the id text.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

#[cfg(test)]
mod tests {
    use super::WorkspaceId;

    #[test]
    fn a_name_becomes_a_slug() {
        let id = WorkspaceId::from_name("Sansys Pay").expect("id");
        assert_eq!(id.as_str(), "sansys-pay");
    }
}
