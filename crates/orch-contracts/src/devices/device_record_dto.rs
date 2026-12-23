use orch_domain::DeviceRecord;
use serde::{Deserialize, Serialize};
use specta::Type;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Type)]
pub struct DeviceRecordDto {
    pub id: String,
    pub name: String,
    pub platform: String,
    pub created_at_unix_ms: i64,
    pub last_seen_at_unix_ms: Option<i64>,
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
