//! [`RevokeDeviceHandler`].

use orch_domain::DeviceId;

use super::output::RevokeDeviceOutput;
use super::query::RevokeDeviceQuery;
use crate::devices::ports::DeviceRegistry;
use crate::shared::ports::{Clock, PortError};

/// Revokes a paired device by id.
pub struct RevokeDeviceHandler<'a> {
    registry: &'a dyn DeviceRegistry,
    clock: &'a dyn Clock,
}

impl<'a> RevokeDeviceHandler<'a> {
    /// Creates the handler.
    pub const fn new(registry: &'a dyn DeviceRegistry, clock: &'a dyn Clock) -> Self {
        Self { registry, clock }
    }

    /// Marks the device revoked and persists it.
    pub async fn handle(&self, query: RevokeDeviceQuery) -> Result<RevokeDeviceOutput, PortError> {
        let id =
            DeviceId::new(query.device_id).map_err(|e| PortError::Validation(e.to_string()))?;
        let mut device = self
            .registry
            .find_device(&id)
            .await?
            .ok_or_else(|| PortError::NotFound("device not found".into()))?;
        let now = i64::try_from(self.clock.unix_millis())
            .map_err(|e| PortError::Repository(format!("clock millis: {e}")))?;
        device.revoke(now);
        self.registry.save_device(&device).await?;
        Ok(RevokeDeviceOutput { device })
    }
}
