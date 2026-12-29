//! [`DoctorCheckDto`].

use domain::DoctorCheck;
use serde::{Deserialize, Serialize};
use specta::Type;

use super::check_category_dto::CheckCategoryDto;
use super::check_remedy_dto::CheckRemedyDto;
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
    /// What was found, as a path, a branch, a version, or a line.
    pub detail: Option<String>,
    /// Optional secondary line (for example version or binary path).
    pub subtitle: Option<String>,
    /// What solves it.
    pub remedy: Option<CheckRemedyDto>,
}

impl From<DoctorCheck> for DoctorCheckDto {
    fn from(value: DoctorCheck) -> Self {
        Self {
            id: value.id().as_str().to_owned(),
            category: value.category().into(),
            severity: value.severity().into(),
            detail: value.detail().map(str::to_owned),
            subtitle: value.subtitle().map(str::to_owned),
            remedy: value.remedy().map(Into::into),
        }
    }
}
