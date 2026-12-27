//! Device pairing and registry DTOs.

mod device_record_dto;
mod pairing_challenge_dto;

pub use device_record_dto::DeviceRecordDto;
pub use pairing_challenge_dto::{
    CompleteDevicePairingBody, CompleteDevicePairingResultDto, PairingChallengeDto,
};
