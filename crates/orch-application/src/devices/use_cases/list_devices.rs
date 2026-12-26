//! [`ListDevicesHandler`].

use crate::devices::ports::DeviceRegistry;
use crate::shared::ports::PortError;
use orch_domain::DeviceRecord;

/// Input for listing paired devices.
#[derive(Debug, Clone, Copy, Default)]
pub struct ListDevicesQuery;

/// Result of listing paired devices.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ListDevicesOutput {
    /// Registered device records.
    pub devices: Vec<DeviceRecord>,
}

/// Lists all paired devices.
pub struct ListDevicesHandler<'a> {
    registry: &'a dyn DeviceRegistry,
}

impl<'a> ListDevicesHandler<'a> {
    /// Creates the handler.
    #[must_use]
    pub const fn new(registry: &'a dyn DeviceRegistry) -> Self {
        Self { registry }
    }

    /// Returns devices from the registry.
    pub async fn handle(&self, _query: ListDevicesQuery) -> Result<ListDevicesOutput, PortError> {
        let devices = self.registry.list_devices().await?;
        Ok(ListDevicesOutput { devices })
    }
}
