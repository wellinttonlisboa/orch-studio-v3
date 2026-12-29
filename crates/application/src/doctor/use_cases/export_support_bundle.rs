//! Export a redacted support bundle for diagnostics.

use crate::agent::ports::InstalledAgentsStore;
use crate::agent_profile::ports::AgentProfileRepository;
use crate::doctor::ports::{ConfigDiskUsagePort, EnvironmentProbe};
use crate::doctor::use_cases::project_facts::ProjectFactsReader;
use crate::doctor::use_cases::run_doctor::{RunDoctorHandler, RunDoctorQuery};
use crate::git::ports::GitWorkspaceInspector;
use crate::journal::ports::{JournalEntryRepository, JournalListCriteria};
use crate::project::ports::{ProjectConfigReader, ProjectRepository, WorkspaceInspector};
use crate::shared::ports::{Clock, PortError};
use crate::system::use_cases::get_system_health::WORKSPACE_VERSION;
use crate::vault::build_secret_redactor::{build_secret_redactor, redact_text};
use crate::vault::ports::VaultSecretRedactionSourcePort;
use crate::worktree::ports::WorktreeMetadataRepository;
use domain::{DoctorCheck, DoctorReport, JournalEntryStatus, JournalSortOrder, SecretRedactor};
use std::path::PathBuf;

/// Empty query; support bundle export uses runtime config only.
#[derive(Debug, Clone, Default)]
pub struct ExportSupportBundleQuery;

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

/// Dependencies required to export a support bundle.
pub struct ExportSupportBundleDeps<'a> {
    /// Code Studio config root for disk usage scan.
    pub config_dir: PathBuf,
    /// Host OS and toolchain probes for doctor.
    pub environment: &'a dyn EnvironmentProbe,
    /// Installed agent snapshot store.
    pub agent_store: &'a dyn InstalledAgentsStore,
    /// Saved agent profiles.
    pub agent_profiles: &'a dyn AgentProfileRepository,
    /// Workspace projects list.
    pub projects: &'a dyn ProjectRepository,
    /// Per-card worktree metadata.
    pub worktrees: &'a dyn WorktreeMetadataRepository,
    /// Activity and terminal journal.
    pub journal: &'a dyn JournalEntryRepository,
    /// Vault literals used for bundle redaction.
    pub vault_redaction: &'a dyn VaultSecretRedactionSourcePort,
    /// Config directory disk usage probe.
    pub config_disk_usage: &'a dyn ConfigDiskUsagePort,
    /// Generic workspace inspector for doctor.
    pub inspector: &'a dyn WorkspaceInspector,
    /// Git-specific workspace inspector.
    pub git_inspector: &'a dyn GitWorkspaceInspector,
    /// Code Studio project config reader.
    pub project_config: &'a dyn ProjectConfigReader,
    /// Wall-clock for timestamps.
    pub clock: &'a dyn Clock,
}

/// Redacts all optional string fields on each doctor check.
#[must_use]
pub fn redact_doctor_report(report: DoctorReport, redactor: &SecretRedactor) -> DoctorReport {
    let project_id = report.project_id().cloned();
    let checks = report.checks().iter().map(|check| redact_doctor_check(check, redactor)).collect();
    DoctorReport::from_checks(project_id, checks, report.checked_at_epoch_ms())
}

fn redact_doctor_check(check: &DoctorCheck, redactor: &SecretRedactor) -> DoctorCheck {
    let redacted = |own: Option<&str>| own.map(|value| redactor.redact(value));
    let own = DoctorCheck::new(check.id().clone(), check.category(), check.severity())
        .with_detail(redacted(check.detail()))
        .with_subtitle(redacted(check.subtitle()));
    match check.remedy() {
        Some(remedy) => own.with_remedy(remedy),
        None => own,
    }
}

const RECENT_JOURNAL_MS: i64 = 7 * 24 * 60 * 60 * 1_000;
const MAX_ERROR_SUMMARIES: usize = 20;

/// Collects and sanitizes a support bundle for export.
pub struct ExportSupportBundleHandler<'a> {
    deps: ExportSupportBundleDeps<'a>,
}

impl<'a> ExportSupportBundleHandler<'a> {
    /// Creates the handler with injected dependencies.
    #[must_use]
    pub const fn new(deps: ExportSupportBundleDeps<'a>) -> Self {
        Self { deps }
    }

    /// Builds a sanitized support bundle snapshot.
    pub async fn handle(
        &self,
        _query: ExportSupportBundleQuery,
    ) -> Result<ExportSupportBundleOutput, PortError> {
        let doctor_handler = RunDoctorHandler {
            environment: self.deps.environment,
            agents: self.deps.agent_store,
            clock: self.deps.clock,
            projects: self.deps.projects,
            facts: ProjectFactsReader {
                inspector: self.deps.inspector,
                git_inspector: self.deps.git_inspector,
                config_reader: self.deps.project_config,
            },
        };
        let doctor_out = doctor_handler.handle(RunDoctorQuery::default()).await?;
        let generated_at_unix_ms = i64::try_from(self.deps.clock.unix_millis())
            .map_err(|_| PortError::Io("clock out of range".to_owned()))?;
        let usage = self.deps.config_disk_usage.measure_config_dir(&self.deps.config_dir).await?;
        let worktree_count = self.count_worktrees().await?;
        let snapshot = self.deps.agent_store.list_installed().await?;
        let agents_detected = u32::try_from(snapshot.agents().len()).unwrap_or(u32::MAX);
        let agents_available =
            u32::try_from(snapshot.agents().iter().filter(|agent| agent.installed()).count())
                .unwrap_or(u32::MAX);
        let agent_profiles = self.deps.agent_profiles.list().await?;
        let agent_profiles_count = u32::try_from(agent_profiles.len()).unwrap_or(u32::MAX);
        let recent_errors = self.recent_journal_errors(generated_at_unix_ms).await?;
        let journal_error_count_recent = u32::try_from(recent_errors.len()).unwrap_or(u32::MAX);
        let redactor = build_secret_redactor(self.deps.vault_redaction).await?;
        let os = redact_text(&redactor, self.deps.environment.host_os());
        let arch = redact_text(&redactor, self.deps.environment.host_arch());
        let version = redact_text(&redactor, WORKSPACE_VERSION);
        let recent_journal_error_summaries =
            recent_errors.into_iter().map(|line| redact_text(&redactor, &line)).collect();
        let doctor = redact_doctor_report(doctor_out.report, &redactor);
        let bundle = SupportBundleSnapshot {
            version,
            os,
            arch,
            generated_at_unix_ms,
            doctor,
            config_disk_usage_bytes: usage.total_bytes,
            config_entries_scanned: usage.entries_scanned,
            worktree_count,
            agents_detected,
            agents_available,
            agent_profiles_count,
            journal_error_count_recent,
            recent_journal_error_summaries,
        };
        Ok(ExportSupportBundleOutput { bundle })
    }

    async fn count_worktrees(&self) -> Result<u32, PortError> {
        let projects = self.deps.projects.list().await?;
        let mut count = 0_u32;
        for project in projects {
            let rows = self.deps.worktrees.list(project.id()).await?;
            count = count.saturating_add(u32::try_from(rows.len()).unwrap_or(u32::MAX));
        }
        Ok(count)
    }

    async fn recent_journal_errors(&self, now_unix_ms: i64) -> Result<Vec<String>, PortError> {
        let since = now_unix_ms.saturating_sub(RECENT_JOURNAL_MS);
        let result = self
            .deps
            .journal
            .list(&JournalListCriteria {
                search: None,
                project_ids: Vec::new(),
                card_ids: Vec::new(),
                actor_kind: None,
                sources: Vec::new(),
                cli_provider: None,
                agent_profile_id: None,
                stage: None,
                created_after_unix_ms: Some(since),
                sort: JournalSortOrder::Recent,
                limit: 500,
                offset: 0,
            })
            .await?;
        let mut lines = Vec::new();
        for entry in result.entries.iter().filter(|e| e.status() == JournalEntryStatus::Error) {
            if lines.len() >= MAX_ERROR_SUMMARIES {
                break;
            }
            let mut parts = vec![entry.command_or_title().to_string()];
            if let Some(summary) = entry.output_summary() {
                parts.push(summary.to_string());
            }
            lines.push(parts.join(" — "));
        }
        Ok(lines)
    }
}
