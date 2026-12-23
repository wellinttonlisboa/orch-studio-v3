//! [`MemoryId`] value object.

use super::error::KnowledgeError;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct MemoryId(String);

impl MemoryId {
    pub fn new(raw: impl Into<String>) -> Result<Self, KnowledgeError> {
        let value = raw.into();
        if value.is_empty() {
            return Err(KnowledgeError::InvalidId(value));
        }
        let valid = value.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_');
        if !valid {
            return Err(KnowledgeError::InvalidId(value));
        }
        Ok(Self(value))
    }

    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}
