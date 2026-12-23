//! Health transport contract.

use orch_application::system::use_cases::get_system_health::{
    GetSystemHealthOutput, SystemHealthStatus,
};
use serde::{Deserialize, Serialize};
use specta::Type;

/// Wire format for health snapshots.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct SystemHealthDto {
    /// Workspace version.
    pub version: String,
    /// Status token.
    pub status: HealthStatusDto,
    /// RFC3339 timestamp.
    pub checked_at: String,
}

/// Health status enumeration on the wire.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "snake_case")]
pub enum HealthStatusDto {
    /// Healthy.
    Ok,
    /// Degraded.
    Degraded,
    /// Unhealthy.
    Unhealthy,
}

impl From<GetSystemHealthOutput> for SystemHealthDto {
    fn from(value: GetSystemHealthOutput) -> Self {
        Self {
            version: value.version,
            status: HealthStatusDto::from(value.status),
            checked_at: value.checked_at,
        }
    }
}

impl From<SystemHealthStatus> for HealthStatusDto {
    fn from(value: SystemHealthStatus) -> Self {
        match value {
            SystemHealthStatus::Ok => Self::Ok,
            SystemHealthStatus::Degraded => Self::Degraded,
            SystemHealthStatus::Unhealthy => Self::Unhealthy,
        }
    }
}
