//! [`RunDoctorOutput`].

use orch_domain::DoctorReport;

/// Doctor run result.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RunDoctorOutput {
    /// Complete diagnostic report.
    pub report: DoctorReport,
}
