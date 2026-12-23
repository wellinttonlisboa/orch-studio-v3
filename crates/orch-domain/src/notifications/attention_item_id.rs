//! [`AttentionItemId`] value object.

use super::error::NotificationError;

/// Stable id for an attention feed row (deterministic across rebuilds).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct AttentionItemId(String);

impl AttentionItemId {
    /// Validates and constructs an attention item id (`[a-zA-Z0-9_-]`).
    pub fn new(raw: impl Into<String>) -> Result<Self, NotificationError> {
        let value = raw.into();
        validate_token(&value)?;
        Ok(Self(value))
    }

    /// Borrow the canonical id string.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

fn validate_token(value: &str) -> Result<(), NotificationError> {
    if value.is_empty() {
        return Err(NotificationError::InvalidAttentionItemId(value.to_owned()));
    }
    let valid = value.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_');
    if !valid {
        return Err(NotificationError::InvalidAttentionItemId(value.to_owned()));
    }
    Ok(())
}
