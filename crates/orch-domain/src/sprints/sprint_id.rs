//! [`SprintId`] value object.

use super::error::SprintError;

/// Stable identifier for a sprint record.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct SprintId(String);

impl SprintId {
    /// Validates and constructs a sprint id (slug: `a-z`, `0-9`, `-`, `_`).
    pub fn new(raw: impl Into<String>) -> Result<Self, SprintError> {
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

fn validate_slug(value: &str) -> Result<(), SprintError> {
    if value.is_empty() {
        return Err(SprintError::InvalidSprintId(value.to_owned()));
    }
    let valid = value.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_');
    if !valid {
        return Err(SprintError::InvalidSprintId(value.to_owned()));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::SprintId;
    use crate::sprints::error::SprintError;

    #[test]
    fn rejects_empty_id() {
        assert_eq!(SprintId::new("").unwrap_err(), SprintError::InvalidSprintId(String::new()));
    }

    #[test]
    fn accepts_slug() {
        let id = SprintId::new("sprint-alpha").expect("valid");
        assert_eq!(id.as_str(), "sprint-alpha");
    }
}
