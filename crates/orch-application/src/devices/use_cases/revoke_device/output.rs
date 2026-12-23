//! [`RevokeDeviceOutput`].

use orch_domain::DeviceRecord;

/// Result of revoking a device.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RevokeDeviceOutput {
    /// Updated device record.
    pub device: DeviceRecord,
}
