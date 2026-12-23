//! Doctor [`DoctorHealthStatusDto`].

use orch_domain::HealthStatus;
use serde::{Deserialize, Serialize};
use specta::Type;

/// Overall doctor health on the wire.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "snake_case")]
pub enum DoctorHealthStatusDto {
    /// All checks passed.
    Healthy,
    /// Warnings present.
    Degraded,
    /// Failures present.
    Unhealthy,
}

impl From<HealthStatus> for DoctorHealthStatusDto {
    fn from(value: HealthStatus) -> Self {
        match value {
            HealthStatus::Healthy => Self::Healthy,
            HealthStatus::Degraded => Self::Degraded,
            HealthStatus::Unhealthy => Self::Unhealthy,
        }
    }
}
