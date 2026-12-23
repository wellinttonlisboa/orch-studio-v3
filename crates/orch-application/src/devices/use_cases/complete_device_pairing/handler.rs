//! [`CompleteDevicePairingHandler`].

use orch_domain::{DeviceId, DeviceRecord};

use super::output::CompleteDevicePairingOutput;
use super::query::CompleteDevicePairingQuery;
use crate::devices::ports::{BearerTokenHasher, DeviceEntropy, DeviceRegistry};
use crate::shared::ports::{Clock, PortError};

/// Consumes a pairing code and registers a device.
pub struct CompleteDevicePairingHandler<'a> {
    registry: &'a dyn DeviceRegistry,
    entropy: &'a dyn DeviceEntropy,
    hasher: &'a dyn BearerTokenHasher,
    clock: &'a dyn Clock,
}

impl<'a> CompleteDevicePairingHandler<'a> {
    /// Creates the handler.
    pub const fn new(
        registry: &'a dyn DeviceRegistry,
        entropy: &'a dyn DeviceEntropy,
        hasher: &'a dyn BearerTokenHasher,
        clock: &'a dyn Clock,
    ) -> Self {
        Self { registry, entropy, hasher, clock }
    }

    /// Validates the code and returns a one-time bearer token.
    pub async fn handle(
        &self,
        query: CompleteDevicePairingQuery,
    ) -> Result<CompleteDevicePairingOutput, PortError> {
        let now = i64::try_from(self.clock.unix_millis())
            .map_err(|e| PortError::Repository(format!("clock millis: {e}")))?;
        let mut challenge = self
            .registry
            .pairing_challenge_by_code(query.code.trim())
            .await?
            .ok_or_else(|| PortError::Validation("invalid or expired pairing code".into()))?;
        if !challenge.is_valid_at(now) {
            return Err(PortError::Validation("invalid or expired pairing code".into()));
        }

        let bearer_token = self.entropy.bearer_token();
        let hash = self.hasher.hash_hex(&bearer_token);
        let id = DeviceId::new(self.entropy.device_id())
            .map_err(|e| PortError::Validation(e.to_string()))?;
        let device = DeviceRecord::new_active(id, query.name, query.platform, hash, now)
            .map_err(|e| PortError::Validation(e.to_string()))?;

        challenge.consume();
        self.registry.update_pairing_challenge(&challenge).await?;
        self.registry.save_device(&device).await?;
        Ok(CompleteDevicePairingOutput { device, bearer_token })
    }
}
