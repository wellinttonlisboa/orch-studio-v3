//! [`DoctorReport`] aggregate snapshot.

use super::check_severity::CheckSeverity;
use super::doctor_check::DoctorCheck;
use super::health_status::HealthStatus;
use crate::project::ProjectId;

/// Full doctor run output.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DoctorReport {
    project_id: Option<ProjectId>,
    overall_status: HealthStatus,
    pass_count: u32,
    warn_count: u32,
    fail_count: u32,
    checks: Vec<DoctorCheck>,
    checked_at_epoch_ms: u64,
}

impl DoctorReport {
    /// Builds a report from completed checks.
    #[must_use]
    pub fn from_checks(
        project_id: Option<ProjectId>,
        checks: Vec<DoctorCheck>,
        checked_at_epoch_ms: u64,
    ) -> Self {
        let pass_count =
            u32::try_from(checks.iter().filter(|c| c.severity() == CheckSeverity::Pass).count())
                .unwrap_or(u32::MAX);
        let warn_count =
            u32::try_from(checks.iter().filter(|c| c.severity() == CheckSeverity::Warn).count())
                .unwrap_or(u32::MAX);
        let fail_count =
            u32::try_from(checks.iter().filter(|c| c.severity() == CheckSeverity::Fail).count())
                .unwrap_or(u32::MAX);
        let overall_status = health_from_checks(&checks);
        Self {
            project_id,
            overall_status,
            pass_count,
            warn_count,
            fail_count,
            checks,
            checked_at_epoch_ms,
        }
    }

    /// Scoped project when running project doctor.
    #[must_use]
    pub fn project_id(&self) -> Option<&ProjectId> {
        self.project_id.as_ref()
    }

    /// Aggregate status.
    #[must_use]
    pub const fn overall_status(&self) -> HealthStatus {
        self.overall_status
    }

    /// Passed check count.
    #[must_use]
    pub const fn pass_count(&self) -> u32 {
        self.pass_count
    }

    /// Warning count.
    #[must_use]
    pub const fn warn_count(&self) -> u32 {
        self.warn_count
    }

    /// Failure count.
    #[must_use]
    pub const fn fail_count(&self) -> u32 {
        self.fail_count
    }

    /// Individual checks.
    #[must_use]
    pub fn checks(&self) -> &[DoctorCheck] {
        &self.checks
    }

    /// Epoch millis when the report was built.
    #[must_use]
    pub const fn checked_at_epoch_ms(&self) -> u64 {
        self.checked_at_epoch_ms
    }
}

fn health_from_checks(checks: &[DoctorCheck]) -> HealthStatus {
    if checks.iter().any(|c| c.severity() == CheckSeverity::Fail) {
        HealthStatus::Unhealthy
    } else if checks.iter().any(|c| c.severity() == CheckSeverity::Warn) {
        HealthStatus::Degraded
    } else {
        HealthStatus::Healthy
    }
}
