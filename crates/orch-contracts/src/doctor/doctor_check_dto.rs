//! [`DoctorCheckDto`].

use orch_domain::DoctorCheck;
use serde::{Deserialize, Serialize};
use specta::Type;

use super::check_category_dto::CheckCategoryDto;
use super::check_severity_dto::CheckSeverityDto;

/// Single doctor check on the wire.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct DoctorCheckDto {
    /// Check slug.
    pub id: String,
    /// Category grouping.
    pub category: CheckCategoryDto,
    /// Severity outcome.
    pub severity: CheckSeverityDto,
    /// i18n title key.
    pub title_key: String,
    /// Optional detail text.
    pub detail: Option<String>,
    /// Optional secondary line (for example version or binary path).
    pub subtitle: Option<String>,
    /// Optional remediation i18n key.
    pub remediation_key: Option<String>,
}

impl From<DoctorCheck> for DoctorCheckDto {
    fn from(value: DoctorCheck) -> Self {
        Self {
            id: value.id().as_str().to_owned(),
            category: value.category().into(),
            severity: value.severity().into(),
            title_key: value.title_key().to_owned(),
            detail: value.detail().map(str::to_owned),
            subtitle: value.subtitle().map(str::to_owned),
            remediation_key: value.remediation_key().map(str::to_owned),
        }
    }
}
