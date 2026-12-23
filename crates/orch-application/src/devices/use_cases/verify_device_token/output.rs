//! [`VerifyDeviceTokenOutput`].

use orch_domain::DeviceRecord;

/// Result of a successful bearer verification.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VerifyDeviceTokenOutput {
    /// Authenticated device.
    pub device: DeviceRecord,
}
