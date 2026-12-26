//! Verification gate configuration and run history DTOs.

mod verification_gate_dto;
mod verification_run_dto;

pub use verification_gate_dto::{UpsertVerificationGateBody, VerificationGateDto};
pub use verification_run_dto::{GateAttemptDto, VerificationRunDto};
