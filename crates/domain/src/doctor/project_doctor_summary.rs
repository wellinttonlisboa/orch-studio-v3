//! Compact per-project doctor rollup for the projects hub.

use super::check_id::CheckId;
use super::check_severity::CheckSeverity;
use super::doctor_check::DoctorCheck;

/// Overall doctor health for a single project card.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProjectDoctorLevel {
    /// All checks passed.
    Ok,
    /// Action recommended but not blocking.
    Warning,
    /// Blocking issue.
    Error,
}

impl ProjectDoctorLevel {
    /// Stable wire token.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Ok => "ok",
            Self::Warning => "warning",
            Self::Error => "error",
        }
    }
}

/// Summary counts and headline status for hub metadata.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProjectDoctorSummary {
    level: ProjectDoctorLevel,
    pass_count: u32,
    warn_count: u32,
    fail_count: u32,
    total_count: u32,
    worst: Option<CheckId>,
}

impl ProjectDoctorSummary {
    /// Healthy project with all checks passing.
    #[must_use]
    pub const fn healthy(total: u32) -> Self {
        Self {
            level: ProjectDoctorLevel::Ok,
            pass_count: total,
            warn_count: 0,
            fail_count: 0,
            total_count: total,
            worst: None,
        }
    }

    /// Counts what passed and what did not, and keeps the worst.
    #[must_use]
    pub fn from_checks(checks: &[DoctorCheck]) -> Self {
        let first = |severity| checks.iter().find(|own| own.severity() == severity);
        let count = |severity| {
            let count = checks.iter().filter(|own| own.severity() == severity).count();
            u32::try_from(count).unwrap_or(u32::MAX)
        };
        let worst = first(CheckSeverity::Fail).or_else(|| first(CheckSeverity::Warn));
        let worst = worst.map(|own| own.id().clone());
        let pass_count = count(CheckSeverity::Pass);
        let warn_count = count(CheckSeverity::Warn);
        let fail_count = count(CheckSeverity::Fail);
        let total_count = pass_count.saturating_add(warn_count).saturating_add(fail_count);
        let level = if fail_count > 0 {
            ProjectDoctorLevel::Error
        } else if warn_count > 0 {
            ProjectDoctorLevel::Warning
        } else {
            ProjectDoctorLevel::Ok
        };
        Self { level, pass_count, warn_count, fail_count, total_count, worst }
    }

    /// The first of the worst checks. None when all passed.
    #[must_use]
    pub const fn worst(&self) -> Option<&CheckId> {
        self.worst.as_ref()
    }

    /// Overall status level.
    #[must_use]
    pub const fn level(&self) -> ProjectDoctorLevel {
        self.level
    }

    /// Passing checks.
    #[must_use]
    pub const fn pass_count(&self) -> u32 {
        self.pass_count
    }

    /// Warning checks.
    #[must_use]
    pub const fn warn_count(&self) -> u32 {
        self.warn_count
    }

    /// Failing checks.
    #[must_use]
    pub const fn fail_count(&self) -> u32 {
        self.fail_count
    }

    /// Total checks considered.
    #[must_use]
    pub const fn total_count(&self) -> u32 {
        self.total_count
    }
}
