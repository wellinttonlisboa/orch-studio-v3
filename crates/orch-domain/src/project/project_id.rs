//! [`ProjectId`] value object.

use super::error::ProjectError;

/// Stable identifier for a registered project.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct ProjectId(String);

impl ProjectId {
    /// Validates and constructs a project id (slug: `a-z`, `0-9`, `-`, `_`).
    pub fn new(raw: impl Into<String>) -> Result<Self, ProjectError> {
        let value = raw.into();
        validate_slug(&value)?;
        Ok(Self(value))
    }

    /// Borrow the canonical slug string.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

fn validate_slug(value: &str) -> Result<(), ProjectError> {
    if value.is_empty() {
        return Err(ProjectError::InvalidProjectId(value.to_owned()));
    }
    let valid = value.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_');
    if !valid {
        return Err(ProjectError::InvalidProjectId(value.to_owned()));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::ProjectId;
    use crate::project::error::ProjectError;

    #[test]
    fn rejects_empty_id() {
        assert_eq!(ProjectId::new("").unwrap_err(), ProjectError::InvalidProjectId(String::new()));
    }

    #[test]
    fn accepts_slug() {
        let id = ProjectId::new("studio-main").expect("valid");
        assert_eq!(id.as_str(), "studio-main");
    }
}
