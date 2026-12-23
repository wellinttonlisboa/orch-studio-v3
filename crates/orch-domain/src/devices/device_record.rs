//! [`DeviceRecord`] persisted metadata for a paired device.

use super::device_id::DeviceId;
use super::error::DeviceError;

/// Stored device entry (bearer token is never persisted in plaintext).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeviceRecord {
    id: DeviceId,
    name: String,
    platform: String,
    token_hash_hex: String,
    created_at_unix_ms: i64,
    last_seen_at_unix_ms: Option<i64>,
    revoked_at_unix_ms: Option<i64>,
}

impl DeviceRecord {
    /// Constructs a newly paired device row.
    pub fn new_active(
        id: DeviceId,
        name: impl Into<String>,
        platform: impl Into<String>,
        token_hash_hex: impl Into<String>,
        created_at_unix_ms: i64,
    ) -> Result<Self, DeviceError> {
        let name = name.into();
        let platform = platform.into();
        if name.trim().is_empty() {
            return Err(DeviceError::InvalidDeviceName(name));
        }
        if platform.trim().is_empty() {
            return Err(DeviceError::InvalidDevicePlatform(platform));
        }
        Ok(Self {
            id,
            name,
            platform,
            token_hash_hex: token_hash_hex.into(),
            created_at_unix_ms,
            last_seen_at_unix_ms: None,
            revoked_at_unix_ms: None,
        })
    }

    /// Rehydrates from persistence (skips name/platform validation).
    pub fn restore(
        id: DeviceId,
        name: String,
        platform: String,
        token_hash_hex: String,
        created_at_unix_ms: i64,
        last_seen_at_unix_ms: Option<i64>,
        revoked_at_unix_ms: Option<i64>,
    ) -> Self {
        Self {
            id,
            name,
            platform,
            token_hash_hex,
            created_at_unix_ms,
            last_seen_at_unix_ms,
            revoked_at_unix_ms,
        }
    }

    /// Stable device id.
    #[must_use]
    pub fn id(&self) -> &DeviceId {
        &self.id
    }

    /// Human-readable device label.
    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Client platform hint (desktop, mobile, cli, ...).
    #[must_use]
    pub fn platform(&self) -> &str {
        &self.platform
    }

    /// SHA-256 hex digest of the bearer token.
    #[must_use]
    pub fn token_hash_hex(&self) -> &str {
        &self.token_hash_hex
    }

    /// Pairing creation time (Unix ms).
    #[must_use]
    pub const fn created_at_unix_ms(&self) -> i64 {
        self.created_at_unix_ms
    }

    /// Last successful authenticated request (Unix ms).
    #[must_use]
    pub const fn last_seen_at_unix_ms(&self) -> Option<i64> {
        self.last_seen_at_unix_ms
    }

    /// Revocation timestamp when set.
    #[must_use]
    pub const fn revoked_at_unix_ms(&self) -> Option<i64> {
        self.revoked_at_unix_ms
    }

    /// Whether the device can authenticate.
    #[must_use]
    pub const fn is_active(&self) -> bool {
        self.revoked_at_unix_ms.is_none()
    }

    /// Records a successful token verification.
    pub fn touch_last_seen(&mut self, now_unix_ms: i64) {
        self.last_seen_at_unix_ms = Some(now_unix_ms);
    }

    /// Marks the device revoked.
    pub fn revoke(&mut self, now_unix_ms: i64) {
        self.revoked_at_unix_ms = Some(now_unix_ms);
    }
}
