//! Device pairing domain errors.

use thiserror::Error;

/// Validation failures for device identifiers and pairing.
#[derive(Debug, Error, PartialEq, Eq)]
pub enum DeviceError {
    /// Device id failed slug validation.
    #[error("request.invalid_id: {0}")]
    InvalidDeviceId(String),

    /// Pairing code format or entropy check failed.
    #[error("device.invalid_code")]
    InvalidPairingCode(String),

    /// Device display name was empty.
    #[error("request.invalid_name")]
    InvalidDeviceName(String),

    /// Platform label was empty.
    #[error("request.invalid_value: {0}")]
    InvalidDevicePlatform(String),
}
