//! [`ExportSupportBundleHandler`].

use orch_domain::{JournalEntryStatus, JournalSortOrder};

use super::deps::ExportSupportBundleDeps;
use super::disk_usage::measure_config_dir_blocking;
use super::output::{ExportSupportBundleOutput, SupportBundleSnapshot};
use super::query::ExportSupportBundleQuery;
use crate::automations::metadata_redactor::{redact_optional, redactor_from_vault_metadata};
use crate::doctor::use_cases::run_doctor::{RunDoctorHandler, RunDoctorQuery};
use crate::journal::ports::JournalListCriteria;
use crate::shared::ports::PortError;
use crate::system::use_cases::get_system_health::WORKSPACE_VERSION;

const RECENT_JOURNAL_MS: i64 = 7 * 24 * 60 * 60 * 1_000;

pub struct ExportSupportBundleHandler<'a> {
    deps: ExportSupportBundleDeps<'a>,
}

impl<'a> ExportSupportBundleHandler<'a> {
    #[must_use]
    pub const fn new(deps: ExportSupportBundleDeps<'a>) -> Self {
        Self { deps }
    }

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
        let config_dir = self.deps.config_dir.clone();
        let (config_disk_usage_bytes, config_entries_scanned) =
            tokio::task::spawn_blocking(move || measure_config_dir_blocking(&config_dir))
                .await
                .map_err(|e| PortError::Repository(format!("join disk usage: {e}")))??;
        let worktree_count = self.count_worktrees().await?;
        let snapshot = self.deps.agent_store.list_installed().await?;
        let agents_detected = u32::try_from(snapshot.agents().len()).unwrap_or(u32::MAX);
        let agents_available =
            u32::try_from(snapshot.agents().iter().filter(|agent| agent.installed()).count())
                .unwrap_or(u32::MAX);
        let agent_profiles = self.deps.agent_profiles.list().await?;
        let agent_profiles_count = u32::try_from(agent_profiles.len()).unwrap_or(u32::MAX);
        let journal_error_count_recent =
            self.count_recent_journal_errors(generated_at_unix_ms).await?;
        let redactor = redactor_from_vault_metadata(self.deps.secret_metadata).await?;
        let os = redact_optional(&redactor, self.deps.environment.host_os());
        let arch = redact_optional(&redactor, self.deps.environment.host_arch());
        let bundle = SupportBundleSnapshot {
            version: WORKSPACE_VERSION.to_owned(),
            os,
            arch,
            generated_at_unix_ms,
            doctor: doctor_out.report,
            config_disk_usage_bytes,
            config_entries_scanned,
            worktree_count,
            agents_detected,
            agents_available,
            agent_profiles_count,
            journal_error_count_recent,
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

    async fn count_recent_journal_errors(&self, now_unix_ms: i64) -> Result<u32, PortError> {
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
        let errors = result
            .entries
            .iter()
            .filter(|entry| entry.status() == JournalEntryStatus::Error)
            .count();
        Ok(u32::try_from(errors).unwrap_or(u32::MAX))
    }
}
