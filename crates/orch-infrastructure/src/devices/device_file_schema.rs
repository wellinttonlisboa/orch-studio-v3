//! JSON schema for the device registry file.

use serde::{Deserialize, Serialize};

/// On-disk device registry.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct DevicesFile {
    /// Paired devices.
    pub devices: Vec<StoredDevice>,
    /// Active pairing challenge, if any.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pairing: Option<StoredPairingChallenge>,
}

/// Serialized device row.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StoredDevice {
    pub id: String,
    pub name: String,
    pub platform: String,
    pub token_hash_hex: String,
    pub created_at_unix_ms: i64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_seen_at_unix_ms: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub revoked_at_unix_ms: Option<i64>,
}

/// Serialized pairing challenge.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StoredPairingChallenge {
    pub code: String,
    pub expires_at_unix_ms: i64,
    pub consumed: bool,
}
