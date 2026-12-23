//! Outbound port for paired devices and pairing challenges.

use orch_domain::{DeviceId, DeviceRecord, PairingChallenge};

use crate::shared::ports::PortError;

/// Persists device metadata and the active pairing challenge.
#[async_trait::async_trait]
pub trait DeviceRegistry: Send + Sync {
    /// Returns the current unconsumed pairing challenge if any.
    async fn active_pairing_challenge(&self) -> Result<Option<PairingChallenge>, PortError>;

    /// Stores a freshly generated pairing challenge (replaces any prior challenge).
    async fn save_pairing_challenge(&self, challenge: &PairingChallenge) -> Result<(), PortError>;

    /// Loads a pairing challenge by code.
    async fn pairing_challenge_by_code(
        &self,
        code: &str,
    ) -> Result<Option<PairingChallenge>, PortError>;

    /// Persists challenge mutations (consumption).
    async fn update_pairing_challenge(&self, challenge: &PairingChallenge)
    -> Result<(), PortError>;

    /// Lists all devices (active and revoked).
    async fn list_devices(&self) -> Result<Vec<DeviceRecord>, PortError>;

    /// Finds a device by id.
    async fn find_device(&self, id: &DeviceId) -> Result<Option<DeviceRecord>, PortError>;

    /// Persists a new or updated device row.
    async fn save_device(&self, device: &DeviceRecord) -> Result<(), PortError>;
}
