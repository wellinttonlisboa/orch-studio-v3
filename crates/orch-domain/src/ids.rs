//! Strongly typed identifiers.

use crate::DomainError;

/// Opaque project identifier (stable string slug).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct ProjectId(String);

impl ProjectId {
    /// Creates a project id after validating non-empty and allowed characters.
    pub fn new(raw: impl Into<String>) -> Result<Self, DomainError> {
        let value = raw.into();
        validate_slug(&value, "project id")?;
        Ok(Self(value))
    }

    /// Borrow the underlying string.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// Opaque card identifier within a project.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct CardId(String);

impl CardId {
    /// Creates a card id after validating non-empty and allowed characters.
    pub fn new(raw: impl Into<String>) -> Result<Self, DomainError> {
        let value = raw.into();
        validate_slug(&value, "card id")?;
        Ok(Self(value))
    }

    /// Borrow the underlying string.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

fn validate_slug(value: &str, field: &'static str) -> Result<(), DomainError> {
    if value.is_empty() {
        return Err(DomainError::EmptyValue { field });
    }
    let valid = value.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_');
    if !valid {
        return Err(match field {
            "project id" => DomainError::InvalidProjectId(value.to_owned()),
            "card id" => DomainError::InvalidCardId(value.to_owned()),
            _ => DomainError::EmptyValue { field },
        });
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{CardId, ProjectId};
    use crate::DomainError;

    #[test]
    fn project_id_rejects_empty() {
        assert_eq!(
            ProjectId::new("").unwrap_err(),
            DomainError::EmptyValue { field: "project id" }
        );
    }

    #[test]
    fn project_id_accepts_slug() {
        let id = ProjectId::new("my-app_01").expect("valid id");
        assert_eq!(id.as_str(), "my-app_01");
    }

    #[test]
    fn card_id_rejects_invalid_chars() {
        assert!(CardId::new("bad id").is_err());
    }
}
