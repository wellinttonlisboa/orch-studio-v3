//! [`SubscriptionId`] value object.

use super::error::NotificationError;

/// Stable id for a registered web push subscription.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct SubscriptionId(String);

impl SubscriptionId {
    /// Validates and constructs a subscription id (`[a-zA-Z0-9_-]`).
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
        return Err(NotificationError::InvalidSubscriptionId(value.to_owned()));
    }
    let valid = value.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_');
    if !valid {
        return Err(NotificationError::InvalidSubscriptionId(value.to_owned()));
    }
    Ok(())
}
