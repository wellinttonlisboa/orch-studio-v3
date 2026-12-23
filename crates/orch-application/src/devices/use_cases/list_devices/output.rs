//! [`ListDevicesOutput`].

use orch_domain::DeviceRecord;

/// Result of listing paired devices.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ListDevicesOutput {
    /// Registered device records.
    pub devices: Vec<DeviceRecord>,
}
