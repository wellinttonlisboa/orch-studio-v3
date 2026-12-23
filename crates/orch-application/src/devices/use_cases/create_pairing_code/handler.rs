//! [`CreatePairingCodeHandler`].

use orch_domain::PairingChallenge;

use super::output::CreatePairingCodeOutput;
use super::query::{CreatePairingCodeQuery, PAIRING_TTL_MS};
use crate::devices::ports::{DeviceEntropy, DeviceRegistry};
use crate::shared::ports::{Clock, PortError};

/// Issues a single-use pairing code.
pub struct CreatePairingCodeHandler<'a> {
    registry: &'a dyn DeviceRegistry,
    entropy: &'a dyn DeviceEntropy,
    clock: &'a dyn Clock,
}

impl<'a> CreatePairingCodeHandler<'a> {
    /// Creates the handler.
    pub const fn new(
        registry: &'a dyn DeviceRegistry,
        entropy: &'a dyn DeviceEntropy,
        clock: &'a dyn Clock,
    ) -> Self {
        Self { registry, entropy, clock }
    }

    /// Generates and persists a pairing challenge.
    pub async fn handle(
        &self,
        _query: CreatePairingCodeQuery,
    ) -> Result<CreatePairingCodeOutput, PortError> {
        let now = i64::try_from(self.clock.unix_millis())
            .map_err(|e| PortError::Repository(format!("clock millis: {e}")))?;
        let code = self.entropy.pairing_code();
        let challenge = PairingChallenge::new(code, now + PAIRING_TTL_MS)
            .map_err(|e| PortError::Validation(e.to_string()))?;
        self.registry.save_pairing_challenge(&challenge).await?;
        Ok(CreatePairingCodeOutput { challenge })
    }
}
