//! [`VerifyDeviceTokenHandler`].

use crate::devices::ports::{BearerTokenHasher, DeviceRegistry};
use crate::shared::ports::{Clock, PortError};
use orch_domain::DeviceRecord;

/// Input for bearer token verification.
#[derive(Debug, Clone)]
pub struct VerifyDeviceTokenQuery {
    /// Raw bearer token from the Authorization header.
    pub bearer_token: String,
}

/// Result of a successful bearer verification.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VerifyDeviceTokenOutput {
    /// Authenticated device.
    pub device: DeviceRecord,
}

/// Validates a bearer token against paired devices.
pub struct VerifyDeviceTokenHandler<'a> {
    registry: &'a dyn DeviceRegistry,
    hasher: &'a dyn BearerTokenHasher,
    clock: &'a dyn Clock,
}

impl<'a> VerifyDeviceTokenHandler<'a> {
    /// Creates the handler.
    pub const fn new(
        registry: &'a dyn DeviceRegistry,
        hasher: &'a dyn BearerTokenHasher,
        clock: &'a dyn Clock,
    ) -> Self {
        Self { registry, hasher, clock }
    }

    /// Returns the matching active device or unauthorized.
    pub async fn handle(
        &self,
        query: VerifyDeviceTokenQuery,
    ) -> Result<VerifyDeviceTokenOutput, PortError> {
        let token = query.bearer_token.trim();
        if token.is_empty() {
            return Err(PortError::Unauthorized("missing bearer token".into()));
        }
        let devices = self.registry.list_devices().await?;
        let now = i64::try_from(self.clock.unix_millis())
            .map_err(|e| PortError::Repository(format!("clock millis: {e}")))?;
        for mut device in devices {
            if !device.is_active() {
                continue;
            }
            if self.hasher.verify(token, device.token_hash_hex()) {
                device.touch_last_seen(now);
                self.registry.save_device(&device).await?;
                return Ok(VerifyDeviceTokenOutput { device });
            }
        }
        Err(PortError::Unauthorized("invalid bearer token".into()))
    }
}
