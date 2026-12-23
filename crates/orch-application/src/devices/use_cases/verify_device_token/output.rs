//! [`VerifyDeviceTokenOutput`].

use orch_domain::DeviceRecord;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VerifyDeviceTokenOutput {
    pub device: DeviceRecord,
}
