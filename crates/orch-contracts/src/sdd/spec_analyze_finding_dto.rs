//! Analyze finding wire type.

use orch_domain::{SpecAnalyzeFinding, SpecAnalyzeSeverity};
use serde::{Deserialize, Serialize};
use specta::Type;

/// One analyze gate finding.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct SpecAnalyzeFindingDto {
    /// `error` or `warning`.
    pub severity: String,
    /// Stable code.
    pub code: String,
    /// Detail message.
    pub message: String,
}

impl From<SpecAnalyzeFinding> for SpecAnalyzeFindingDto {
    fn from(value: SpecAnalyzeFinding) -> Self {
        let severity = match value.severity {
            SpecAnalyzeSeverity::Error => "error",
            SpecAnalyzeSeverity::Warning => "warning",
        };
        Self { severity: severity.into(), code: value.code, message: value.message }
    }
}
