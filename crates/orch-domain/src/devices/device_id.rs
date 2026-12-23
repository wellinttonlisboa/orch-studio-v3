//! [`DeviceId`] value object.

use super::error::DeviceError;

/// Stable identifier for a paired HTTP client device.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct DeviceId(String);

impl DeviceId {
    /// Validates and constructs a device id (`[a-zA-Z0-9_-]`).
    pub fn new(raw: impl Into<String>) -> Result<Self, DeviceError> {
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

fn validate_token(value: &str) -> Result<(), DeviceError> {
    if value.is_empty() {
        return Err(DeviceError::InvalidDeviceId(value.to_owned()));
    }
    let valid = value.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_');
    if !valid {
        return Err(DeviceError::InvalidDeviceId(value.to_owned()));
    }
    Ok(())
}
