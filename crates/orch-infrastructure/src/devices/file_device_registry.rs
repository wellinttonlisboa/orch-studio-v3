//! File-backed [`DeviceRegistry`] at `~/.orch-v3/devices.json`.

use std::path::{Path, PathBuf};

use orch_application::devices::ports::DeviceRegistry;
use orch_application::shared::ports::PortError;
use orch_domain::{DeviceId, DeviceRecord, PairingChallenge};

use crate::shared::safe_project_path::{atomic_write, guard_persistence_file_path};

use subtle::ConstantTimeEq;

use super::device_file_schema::{DevicesFile, StoredDevice, StoredPairingChallenge};
use super::device_paths::devices_file_path;

/// Persists paired devices and the active pairing challenge.
pub struct FileDeviceRegistry {
    path: PathBuf,
}

impl FileDeviceRegistry {
    /// Default global registry path.
    #[must_use]
    pub fn new() -> Self {
        Self { path: devices_file_path() }
    }

    /// Registry at an explicit file path (isolated integration tests or custom layouts).
    #[must_use]
    pub fn with_path(path: PathBuf) -> Self {
        Self { path }
    }

    fn guard_path(path: &Path) -> Result<(), PortError> {
        guard_persistence_file_path(path, "devices file")
    }

    fn pairing_codes_match(stored: &str, presented: &str) -> bool {
        if stored.len() != presented.len() {
            return false;
        }
        stored.as_bytes().ct_eq(presented.as_bytes()).into()
    }

    async fn load(&self) -> Result<DevicesFile, PortError> {
        Self::guard_path(&self.path)?;
        if !self.path.exists() {
            return Ok(DevicesFile::default());
        }
        let bytes = tokio::fs::read(&self.path)
            .await
            .map_err(|e| PortError::Repository(format!("read {}: {e}", self.path.display())))?;
        serde_json::from_slice(&bytes)
            .map_err(|e| PortError::Repository(format!("parse devices: {e}")))
    }

    async fn persist(&self, file: &DevicesFile) -> Result<(), PortError> {
        Self::guard_path(&self.path)?;
        let bytes = serde_json::to_vec_pretty(file)
            .map_err(|e| PortError::Repository(format!("encode devices: {e}")))?;
        atomic_write(&self.path, &bytes).await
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

impl Default for FileDeviceRegistry {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait::async_trait]
impl DeviceRegistry for FileDeviceRegistry {
    async fn active_pairing_challenge(&self) -> Result<Option<PairingChallenge>, PortError> {
        let file = self.load().await?;
        let Some(stored) = file.pairing else {
            return Ok(None);
        };
        Ok(Some(PairingChallenge::restore(stored.code, stored.expires_at_unix_ms, stored.consumed)))
    }

    async fn save_pairing_challenge(&self, challenge: &PairingChallenge) -> Result<(), PortError> {
        let mut file = self.load().await?;
        file.pairing = Some(StoredPairingChallenge {
            code: challenge.code().to_owned(),
            expires_at_unix_ms: challenge.expires_at_unix_ms(),
            consumed: challenge.consumed(),
        });
        self.persist(&file).await
    }

    async fn pairing_challenge_by_code(
        &self,
        code: &str,
    ) -> Result<Option<PairingChallenge>, PortError> {
        let file = self.load().await?;
        let Some(stored) = file.pairing else {
            return Ok(None);
        };
        if !Self::pairing_codes_match(&stored.code, code) {
            return Ok(None);
        }
        Ok(Some(PairingChallenge::restore(stored.code, stored.expires_at_unix_ms, stored.consumed)))
    }

    async fn update_pairing_challenge(
        &self,
        challenge: &PairingChallenge,
    ) -> Result<(), PortError> {
        self.save_pairing_challenge(challenge).await
    }

    async fn list_devices(&self) -> Result<Vec<DeviceRecord>, PortError> {
        let file = self.load().await?;
        file.devices.into_iter().map(Self::device_from_stored).collect()
    }

    async fn find_device(&self, id: &DeviceId) -> Result<Option<DeviceRecord>, PortError> {
        let file = self.load().await?;
        for row in file.devices {
            if row.id == id.as_str() {
                return Self::device_from_stored(row).map(Some);
            }
        }
        Ok(None)
    }

    async fn save_device(&self, device: &DeviceRecord) -> Result<(), PortError> {
        let mut file = self.load().await?;
        let stored = Self::device_to_stored(device);
        if let Some(existing) = file.devices.iter_mut().find(|row| row.id == stored.id) {
            *existing = stored;
        } else {
            file.devices.push(stored);
        }
        self.persist(&file).await
    }
}

#[cfg(test)]
mod tests {
    use super::FileDeviceRegistry;
    use crate::shared::safe_project_path::guard_persistence_file_path;
    use orch_application::devices::ports::DeviceRegistry;
    use tempfile::TempDir;

    #[cfg(unix)]
    #[test]
    fn load_rejects_dangling_symlink_devices_file() {
        let dir = TempDir::new().expect("dir");
        let missing = dir.path().join("missing.json");
        let link = dir.path().join("devices.json");
        std::os::unix::fs::symlink(&missing, &link).expect("symlink");
        guard_persistence_file_path(&link, "devices file").expect_err("guard");
        let registry = FileDeviceRegistry::with_path(link);
        let err = tokio::runtime::Runtime::new()
            .expect("runtime")
            .block_on(registry.list_devices())
            .expect_err("load");
        assert!(matches!(err, orch_application::shared::ports::PortError::Repository(_)));
    }
}
