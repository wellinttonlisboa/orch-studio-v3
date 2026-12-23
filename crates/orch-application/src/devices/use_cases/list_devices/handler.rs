//! [`ListDevicesHandler`].

use super::output::ListDevicesOutput;
use super::query::ListDevicesQuery;
use crate::devices::ports::DeviceRegistry;
use crate::shared::ports::PortError;

pub struct ListDevicesHandler<'a> {
    registry: &'a dyn DeviceRegistry,
}

impl<'a> ListDevicesHandler<'a> {
    #[must_use]
    pub const fn new(registry: &'a dyn DeviceRegistry) -> Self {
        Self { registry }
    }

    pub async fn handle(&self, _query: ListDevicesQuery) -> Result<ListDevicesOutput, PortError> {
        let devices = self.registry.list_devices().await?;
        Ok(ListDevicesOutput { devices })
    }
}
