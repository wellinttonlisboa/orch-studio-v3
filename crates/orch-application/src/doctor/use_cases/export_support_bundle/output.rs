//! [`ExportSupportBundleOutput`].

use orch_domain::DoctorReport;

/// Sanitized support bundle fields.
#[derive(Debug, Clone)]
pub struct SupportBundleSnapshot {
    pub version: String,
    pub os: String,
    pub arch: String,
    pub generated_at_unix_ms: i64,
    pub doctor: DoctorReport,
    pub config_disk_usage_bytes: u64,
    pub config_entries_scanned: u32,
    pub worktree_count: u32,
    pub agents_detected: u32,
    pub agents_available: u32,
    pub agent_profiles_count: u32,
    pub journal_error_count_recent: u32,
}

#[derive(Debug, Clone)]
pub struct ExportSupportBundleOutput {
    pub bundle: SupportBundleSnapshot,
}
