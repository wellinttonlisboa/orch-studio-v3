use super::device_record_dto::DeviceRecordDto;
use orch_domain::PairingChallenge;
use serde::{Deserialize, Serialize};
use specta::Type;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Type)]
pub struct PairingChallengeDto {
    pub code: String,
    pub expires_at_unix_ms: i64,
}

impl From<PairingChallenge> for PairingChallengeDto {
    fn from(value: PairingChallenge) -> Self {
        Self { code: value.code().to_owned(), expires_at_unix_ms: value.expires_at_unix_ms() }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Type)]
pub struct CompleteDevicePairingBody {
    pub code: String,
    pub name: String,
    pub platform: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Type)]
pub struct CompleteDevicePairingResultDto {
    pub device: DeviceRecordDto,
    pub bearer_token: String,
}
