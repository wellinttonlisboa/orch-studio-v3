//! [`CheckSeverityDto`].

use orch_domain::CheckSeverity;
use serde::{Deserialize, Serialize};
use specta::Type;

/// Wire format for check severity.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "snake_case")]
pub enum CheckSeverityDto {
    /// Passed.
    Pass,
    /// Warning.
    Warn,
    /// Failed.
    Fail,
}

impl From<CheckSeverity> for CheckSeverityDto {
    fn from(value: CheckSeverity) -> Self {
        match value {
            CheckSeverity::Pass => Self::Pass,
            CheckSeverity::Warn => Self::Warn,
            CheckSeverity::Fail => Self::Fail,
        }
    }
}
