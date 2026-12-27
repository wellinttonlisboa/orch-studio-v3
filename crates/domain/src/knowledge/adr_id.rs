//! [`AdrId`] value object.

use super::error::KnowledgeError;

/// Stable identifier for an ADR record.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct AdrId(String);

impl AdrId {
    pub fn new(raw: impl Into<String>) -> Result<Self, KnowledgeError> {
        let value = raw.into();
        validate_slug(&value)?;
        Ok(Self(value))
    }

    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

fn validate_slug(value: &str) -> Result<(), KnowledgeError> {
    if value.is_empty() {
        return Err(KnowledgeError::InvalidId(value.to_owned()));
    }
    let valid = value.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_');
    if !valid {
        return Err(KnowledgeError::InvalidId(value.to_owned()));
    }
    Ok(())
}
