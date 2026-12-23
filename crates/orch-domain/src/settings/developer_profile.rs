//! [`DeveloperProfile`] optional identity fields.

use super::error::SettingsError;

/// Optional developer identity shown in Orch Studio.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct DeveloperProfile {
    name: Option<String>,
    email: Option<String>,
    handle: Option<String>,
}

impl DeveloperProfile {
    /// Creates a profile validating optional fields when present.
    pub fn new(
        name: Option<String>,
        email: Option<String>,
        handle: Option<String>,
    ) -> Result<Self, SettingsError> {
        if let Some(ref value) = name {
            validate_optional_label(value, "name")?;
        }
        if let Some(ref value) = email {
            validate_email(value)?;
        }
        if let Some(ref value) = handle {
            validate_handle(value)?;
        }
        Ok(Self { name, email, handle })
    }

    /// Display name when set.
    #[must_use]
    /// Returns `name`.
    pub fn name(&self) -> Option<&str> {
        self.name.as_deref()
    }

    /// Email when set.
    #[must_use]
    /// Returns `email`.
    pub fn email(&self) -> Option<&str> {
        self.email.as_deref()
    }

    /// Handle / username when set.
    #[must_use]
    /// Returns `handle`.
    pub fn handle(&self) -> Option<&str> {
        self.handle.as_deref()
    }
}

fn validate_optional_label(value: &str, field: &str) -> Result<(), SettingsError> {
    if value.trim().is_empty() {
        return Err(SettingsError::InvalidProfileField(format!("empty {field}")));
    }
    Ok(())
}

fn validate_email(value: &str) -> Result<(), SettingsError> {
    let trimmed = value.trim();
    if trimmed.is_empty() || !trimmed.contains('@') {
        return Err(SettingsError::InvalidProfileField(format!("invalid email: {value}")));
    }
    Ok(())
}

fn validate_handle(value: &str) -> Result<(), SettingsError> {
    let trimmed = value.trim();
    if trimmed.is_empty() {
        return Err(SettingsError::InvalidProfileField("empty handle".into()));
    }
    let valid = trimmed.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_');
    if !valid {
        return Err(SettingsError::InvalidProfileField(format!("invalid handle: {value}")));
    }
    Ok(())
}
