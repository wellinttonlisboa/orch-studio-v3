//! [`RevokeDeviceOutput`].

use orch_domain::DeviceRecord;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RevokeDeviceOutput {
    pub device: DeviceRecord,
}
