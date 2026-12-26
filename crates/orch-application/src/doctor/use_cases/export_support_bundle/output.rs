//! Support bundle use-case output types.

use orch_domain::DoctorReport;

/// Sanitized support bundle fields ready for transport mapping.
#[derive(Debug, Clone)]
pub struct SupportBundleSnapshot {
    /// Application build or workspace version string.
    pub version: String,
    /// Host operating system label.
    pub os: String,
    /// Host CPU architecture label.
    pub arch: String,
    /// Epoch millis when the bundle was generated.
    pub generated_at_unix_ms: i64,
    /// Redacted doctor probe report.
    pub doctor: DoctorReport,
    /// Total bytes under the config directory tree.
    pub config_disk_usage_bytes: u64,
    /// Config directory entries visited during the scan.
    pub config_entries_scanned: u32,
    /// Registered git worktrees across projects.
    pub worktree_count: u32,
    /// Installed agents known to the registry.
    pub agents_detected: u32,
    /// Agents marked available on this machine.
    pub agents_available: u32,
    /// Saved agent profile rows.
    pub agent_profiles_count: u32,
    /// Journal errors in the recent window.
    pub journal_error_count_recent: u32,
    /// Redacted one-line summaries for recent journal errors.
    pub recent_journal_error_summaries: Vec<String>,
}

/// Successful export result wrapping the snapshot.
#[derive(Debug, Clone)]
pub struct ExportSupportBundleOutput {
    /// Sanitized bundle payload.
    pub bundle: SupportBundleSnapshot,
}
