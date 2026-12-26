//! [`SqliteDeviceRegistry`].

use orch_application::devices::ports::DeviceRegistry;
use orch_application::shared::ports::PortError;
use orch_domain::{DeviceId, DeviceRecord, PairingChallenge};
use subtle::ConstantTimeEq;

use super::stored_device::{StoredDevice, StoredPairingChallenge};
use crate::shared::database::{Database, Records};

/// Only one pairing is open at a time.
const ACTIVE: &str = "active";

/// Paired devices and the open pairing.
pub struct SqliteDeviceRegistry {
    devices: Records<StoredDevice>,
    pairings: Records<StoredPairingChallenge>,
}

impl SqliteDeviceRegistry {
    /// Works on the database of this machine.
    #[must_use]
    pub fn new(database: Database) -> Self {
        Self {
            devices: Records::new(database.clone(), "device"),
            pairings: Records::new(database, "pairing"),
        }
    }

    fn pairing_codes_match(stored: &str, presented: &str) -> bool {
        if stored.len() != presented.len() {
            return false;
        }
        stored.as_bytes().ct_eq(presented.as_bytes()).into()
    }

    fn device_to_stored(device: &DeviceRecord) -> StoredDevice {
        StoredDevice {
            id: device.id().as_str().to_owned(),
            name: device.name().to_owned(),
            platform: device.platform().to_owned(),
            token_hash_hex: device.token_hash_hex().to_owned(),
            created_at_unix_ms: device.created_at_unix_ms(),
            last_seen_at_unix_ms: device.last_seen_at_unix_ms(),
            revoked_at_unix_ms: device.revoked_at_unix_ms(),
        }
    }

    fn device_from_stored(row: StoredDevice) -> Result<DeviceRecord, PortError> {
        let id = DeviceId::new(row.id).map_err(|e| PortError::Repository(e.to_string()))?;
        Ok(DeviceRecord::restore(
            id,
            row.name,
            row.platform,
            row.token_hash_hex,
            row.created_at_unix_ms,
            row.last_seen_at_unix_ms,
            row.revoked_at_unix_ms,
        ))
    }
}

#[async_trait::async_trait]
impl DeviceRegistry for SqliteDeviceRegistry {
    async fn active_pairing_challenge(&self) -> Result<Option<PairingChallenge>, PortError> {
        let stored = self.pairings.find("", ACTIVE).await?;
        Ok(stored
            .map(|own| PairingChallenge::restore(own.code, own.expires_at_unix_ms, own.consumed)))
    }

    async fn save_pairing_challenge(&self, challenge: &PairingChallenge) -> Result<(), PortError> {
        let stored = StoredPairingChallenge {
            code: challenge.code().to_owned(),
            expires_at_unix_ms: challenge.expires_at_unix_ms(),
            consumed: challenge.consumed(),
        };
        self.pairings.save("", ACTIVE, &stored).await
    }

    async fn pairing_challenge_by_code(
        &self,
        code: &str,
    ) -> Result<Option<PairingChallenge>, PortError> {
        let active = self.active_pairing_challenge().await?;
        Ok(active.filter(|own| Self::pairing_codes_match(own.code(), code)))
    }

    async fn update_pairing_challenge(
        &self,
        challenge: &PairingChallenge,
    ) -> Result<(), PortError> {
        self.save_pairing_challenge(challenge).await
    }

    async fn list_devices(&self) -> Result<Vec<DeviceRecord>, PortError> {
        self.devices.all("").await?.into_iter().map(Self::device_from_stored).collect()
    }

    async fn find_device(&self, id: &DeviceId) -> Result<Option<DeviceRecord>, PortError> {
        self.devices.find("", id.as_str()).await?.map(Self::device_from_stored).transpose()
    }

    async fn save_device(&self, device: &DeviceRecord) -> Result<(), PortError> {
        self.devices.save("", device.id().as_str(), &Self::device_to_stored(device)).await
    }
}
