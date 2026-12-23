//! [`DoctorReportDto`].

use orch_application::doctor::use_cases::run_doctor::RunDoctorOutput;
use orch_domain::DoctorReport;
use serde::{Deserialize, Serialize};
use specta::Type;

use super::doctor_check_dto::DoctorCheckDto;
use super::health_status_dto::DoctorHealthStatusDto;

/// Doctor report on the wire.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct DoctorReportDto {
    /// Scoped project id when project doctor ran.
    pub project_id: Option<String>,
    /// Aggregate health.
    pub overall_status: DoctorHealthStatusDto,
    /// Pass count.
    pub pass_count: u32,
    /// Warning count.
    pub warn_count: u32,
    /// Failure count.
    pub fail_count: u32,
    /// Individual checks.
    pub checks: Vec<DoctorCheckDto>,
    /// Checked at epoch milliseconds.
    #[specta(type = f64)]
    pub checked_at_epoch_ms: u64,
}

impl From<DoctorReport> for DoctorReportDto {
    fn from(value: DoctorReport) -> Self {
        Self {
            project_id: value.project_id().map(|id| id.as_str().to_owned()),
            overall_status: value.overall_status().into(),
            pass_count: value.pass_count(),
            warn_count: value.warn_count(),
            fail_count: value.fail_count(),
            checks: value.checks().iter().cloned().map(Into::into).collect(),
            checked_at_epoch_ms: value.checked_at_epoch_ms(),
        }
    }
}

impl From<RunDoctorOutput> for DoctorReportDto {
    fn from(value: RunDoctorOutput) -> Self {
        value.report.into()
    }
}
