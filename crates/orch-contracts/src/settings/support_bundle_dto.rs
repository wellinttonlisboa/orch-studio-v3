//! HTTP DTO for the diagnostics support bundle.

use orch_application::doctor::use_cases::export_support_bundle::SupportBundleSnapshot;
use serde::{Deserialize, Serialize};
use specta::Type;

use crate::doctor::DoctorReportDto;

/// Redacted support bundle returned by `GET /api/v3/support-bundle`.
#[derive(Debug, Clone, Serialize, Deserialize, Type)]
pub struct SupportBundleDto {
    /// Workspace or application version string.
    pub version: String,
    /// Host operating system label.
    pub os: String,
    /// Host CPU architecture label.
    pub arch: String,
    /// Epoch millis when the bundle was generated.
    #[specta(type = f64)]
    pub generated_at_unix_ms: i64,
    /// Redacted doctor probe report.
    pub doctor: DoctorReportDto,
    /// Total bytes under the Orch config directory.
    #[specta(type = f64)]
    pub config_disk_usage_bytes: u64,
    /// Config directory entries visited during the disk scan.
    #[specta(type = f64)]
    pub config_entries_scanned: u32,
    /// Registered git worktrees across projects.
    #[specta(type = f64)]
    pub worktree_count: u32,
    /// Installed agents known to the registry.
    #[specta(type = f64)]
    pub agents_detected: u32,
    /// Agents marked available on this machine.
    #[specta(type = f64)]
    pub agents_available: u32,
    /// Saved agent profile rows.
    #[specta(type = f64)]
    pub agent_profiles_count: u32,
    /// Journal errors in the recent export window.
    #[specta(type = f64)]
    pub journal_error_count_recent: u32,
    /// Redacted one-line summaries for recent journal errors.
    pub recent_journal_error_summaries: Vec<String>,
}

impl From<SupportBundleSnapshot> for SupportBundleDto {
    fn from(value: SupportBundleSnapshot) -> Self {
        Self {
            version: value.version,
            os: value.os,
            arch: value.arch,
            generated_at_unix_ms: value.generated_at_unix_ms,
            doctor: value.doctor.into(),
            config_disk_usage_bytes: value.config_disk_usage_bytes,
            config_entries_scanned: value.config_entries_scanned,
            worktree_count: value.worktree_count,
            agents_detected: value.agents_detected,
            agents_available: value.agents_available,
            agent_profiles_count: value.agent_profiles_count,
            journal_error_count_recent: value.journal_error_count_recent,
            recent_journal_error_summaries: value.recent_journal_error_summaries,
        }
    }
}
