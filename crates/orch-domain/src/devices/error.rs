//! Device pairing domain errors.

use thiserror::Error;

/// Validation failures for device identifiers and pairing.
#[derive(Debug, Error, PartialEq, Eq)]
pub enum DeviceError {
    /// Device id failed slug validation.
    #[error("invalid device id: {0}")]
    InvalidDeviceId(String),

    /// Pairing code format or entropy check failed.
    #[error("invalid pairing code: {0}")]
    InvalidPairingCode(String),

    /// Device display name was empty.
    #[error("invalid device name: {0}")]
    InvalidDeviceName(String),

    /// Platform label was empty.
    #[error("invalid device platform: {0}")]
    InvalidDevicePlatform(String),
}
