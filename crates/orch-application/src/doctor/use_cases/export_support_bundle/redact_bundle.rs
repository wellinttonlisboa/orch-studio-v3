//! Redacts every user-visible string in a support bundle snapshot.

use orch_domain::{DoctorCheck, DoctorReport, SecretRedactor};

/// Redacts all optional string fields on each doctor check.
#[must_use]
pub fn redact_doctor_report(report: DoctorReport, redactor: &SecretRedactor) -> DoctorReport {
    let project_id = report.project_id().cloned();
    let checks = report.checks().iter().map(|check| redact_doctor_check(check, redactor)).collect();
    DoctorReport::from_checks(project_id, checks, report.checked_at_epoch_ms())
}

fn redact_doctor_check(check: &DoctorCheck, redactor: &SecretRedactor) -> DoctorCheck {
    DoctorCheck::new(
        check.id().clone(),
        check.category(),
        check.severity(),
        redactor.redact(check.title_key()),
        check.detail().map(|value| redactor.redact(value)),
        check.subtitle().map(|value| redactor.redact(value)),
        check.remediation_key().map(|value| redactor.redact(value)),
    )
}
