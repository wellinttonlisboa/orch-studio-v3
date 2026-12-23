//! [`ListDevicesOutput`].

use orch_domain::DeviceRecord;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ListDevicesOutput {
    pub devices: Vec<DeviceRecord>,
}
