//! Device pairing transport types.

use super::device_record_dto::DeviceRecordDto;
use orch_domain::PairingChallenge;
use serde::{Deserialize, Serialize};
use specta::Type;

/// Short-lived code shown on the host for remote pairing.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct PairingChallengeDto {
    /// Numeric or alphanumeric pairing code.
    pub code: String,
    /// Expiry instant (Unix ms).
    pub expires_at_unix_ms: i64,
}

impl From<PairingChallenge> for PairingChallengeDto {
    fn from(value: PairingChallenge) -> Self {
        Self { code: value.code().to_owned(), expires_at_unix_ms: value.expires_at_unix_ms() }
    }
}

/// Client metadata submitted to complete pairing.
#[derive(Debug, Clone, Serialize, Deserialize, Type)]
pub struct CompleteDevicePairingBody {
    /// Pairing code from the host.
    pub code: String,
    /// Device display name.
    pub name: String,
    /// Client platform token.
    pub platform: String,
}

/// New device plus one-time bearer secret.
#[derive(Debug, Clone, Serialize, Deserialize, Type)]
pub struct CompleteDevicePairingResultDto {
    /// Registered device record.
    pub device: DeviceRecordDto,
    /// Plain bearer token (shown once).
    pub bearer_token: String,
}
