//! [`ExportSupportBundleHandler`].

use orch_domain::{JournalEntryStatus, JournalSortOrder};

use super::deps::ExportSupportBundleDeps;
use super::output::{ExportSupportBundleOutput, SupportBundleSnapshot};
use super::query::ExportSupportBundleQuery;
use super::redact_bundle::redact_doctor_report;
use crate::doctor::use_cases::run_doctor::{RunDoctorHandler, RunDoctorQuery};
use crate::journal::ports::JournalListCriteria;
use crate::shared::ports::PortError;
use crate::system::use_cases::get_system_health::WORKSPACE_VERSION;
use crate::vault::build_secret_redactor::{build_secret_redactor, redact_text};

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
        let doctor_handler = RunDoctorHandler::new(
            self.deps.environment,
            self.deps.agents,
            self.deps.clock,
            None,
            self.deps.inspector,
            Some(self.deps.git_inspector),
            Some(self.deps.project_config),
        );
        let doctor_out = doctor_handler.handle(RunDoctorQuery { project_id: None }).await?;
        let generated_at_unix_ms = i64::try_from(self.deps.clock.unix_millis())
            .map_err(|_| PortError::Validation("clock out of range".into()))?;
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
            let mut parts = vec![entry.command_or_title().to_owned()];
            if let Some(summary) = entry.output_summary() {
                parts.push(summary.to_owned());
            }
            lines.push(parts.join(" — "));
        }
        Ok(lines)
    }
}
