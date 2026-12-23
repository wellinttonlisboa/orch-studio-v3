//! Paired device on the wire.

use orch_domain::DeviceRecord;
use serde::{Deserialize, Serialize};
use specta::Type;

/// Registered client device.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct DeviceRecordDto {
    /// Stable device id.
    pub id: String,
    /// Human-readable label.
    pub name: String,
    /// OS or client platform token.
    pub platform: String,
    /// Created at (Unix ms).
    pub created_at_unix_ms: i64,
    /// Last authenticated request (Unix ms).
    pub last_seen_at_unix_ms: Option<i64>,
    /// Revoked at (Unix ms), when set.
    pub revoked_at_unix_ms: Option<i64>,
}

impl From<DeviceRecord> for DeviceRecordDto {
    fn from(value: DeviceRecord) -> Self {
        Self {
            id: value.id().as_str().to_owned(),
            name: value.name().to_owned(),
            platform: value.platform().to_owned(),
            created_at_unix_ms: value.created_at_unix_ms(),
            last_seen_at_unix_ms: value.last_seen_at_unix_ms(),
            revoked_at_unix_ms: value.revoked_at_unix_ms(),
        }
    }
}
