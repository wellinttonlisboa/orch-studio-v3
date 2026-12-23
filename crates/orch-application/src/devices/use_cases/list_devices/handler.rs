//! [`ListDevicesHandler`].

use super::output::ListDevicesOutput;
use super::query::ListDevicesQuery;
use crate::devices::ports::DeviceRegistry;
use crate::shared::ports::PortError;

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
