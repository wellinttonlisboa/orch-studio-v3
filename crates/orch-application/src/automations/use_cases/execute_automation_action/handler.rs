//! [`ExecuteAutomationActionHandler`].

use orch_domain::{
    AutomationRun, AutomationRunCreateParams, AutomationRunId, AutomationRunStatus, CardId,
    JournalActorKind, JournalEntryId, JournalEntryRecord, JournalEntryStatus, JournalSource,
    ProjectId,
};

use super::input::ExecuteAutomationActionInput;
use super::output::ExecuteAutomationActionOutput;
use crate::automations::metadata_redactor::{redact_optional, redactor_from_vault_metadata};
use crate::automations::ports::{
    AutomationActionExecutor, AutomationActionRequest, AutomationRunRepository,
};
use crate::journal::ports::JournalEntryRepository;
use crate::shared::ports::{Clock, PortError};
use crate::vault::ports::SecretMetadataRepository;

fn truncate_summary(text: &str) -> String {
    const LIMIT: usize = 500;
    if text.len() <= LIMIT {
        return text.to_owned();
    }
    let end = text.floor_char_boundary(LIMIT);
    let mut cut = text[..end].to_owned();
    cut.push('…');
    cut
}

/// Executes one automation action, records history, and journals activity.
pub struct ExecuteAutomationActionHandler<'a> {
    executor: &'a dyn AutomationActionExecutor,
    runs: &'a dyn AutomationRunRepository,
    journal: &'a dyn JournalEntryRepository,
    secret_metadata: &'a dyn SecretMetadataRepository,
    clock: &'a dyn Clock,
}

impl<'a> ExecuteAutomationActionHandler<'a> {
    /// Creates the handler.
    #[must_use]
    pub const fn new(
        executor: &'a dyn AutomationActionExecutor,
        runs: &'a dyn AutomationRunRepository,
        journal: &'a dyn JournalEntryRepository,
        secret_metadata: &'a dyn SecretMetadataRepository,
        clock: &'a dyn Clock,
    ) -> Self {
        Self { executor, runs, journal, secret_metadata, clock }
    }

    /// Runs the action and persists run + journal rows.
    pub async fn handle(
        &self,
        input: ExecuteAutomationActionInput,
    ) -> Result<ExecuteAutomationActionOutput, PortError> {
        let started_at = i64::try_from(self.clock.unix_millis())
            .map_err(|_| PortError::Validation("clock out of range".into()))?;
        let run_id = AutomationRunId::new(format!("arun-{started_at}-{}", input.source_id))
            .map_err(|e| PortError::Validation(e.to_string()))?;
        let result = self
            .executor
            .execute(AutomationActionRequest {
                action_kind: input.action_kind,
                action_payload: input.action_payload.clone(),
                project_id: input.project_id.clone(),
                card_id: input.card_id.clone(),
                source_label: input.source_name.clone(),
            })
            .await?;
        let finished_at = i64::try_from(self.clock.unix_millis())
            .map_err(|_| PortError::Validation("clock out of range".into()))?;
        let redactor = redactor_from_vault_metadata(self.secret_metadata).await?;
        let summary = redact_optional(&redactor, &truncate_summary(&result.summary));
        let source_id = input.source_id.clone();
        let run = AutomationRun::new(AutomationRunCreateParams {
            id: run_id,
            source_kind: input.source_kind,
            source_id,
            source_name: input.source_name.clone(),
            project_id: input.project_id.clone(),
            action_kind: input.action_kind,
            status: result.status,
            summary: summary.clone(),
            duration_ms: result.duration_ms,
            started_at_unix_ms: started_at,
            finished_at_unix_ms: finished_at,
        })
        .map_err(|e| PortError::Validation(e.to_string()))?;
        self.runs.record(&run).await?;
        if result.status != AutomationRunStatus::Skipped {
            self.record_journal(&input, &summary, result.status, finished_at).await?;
        }
        Ok(ExecuteAutomationActionOutput { run })
    }

    async fn record_journal(
        &self,
        input: &ExecuteAutomationActionInput,
        summary: &str,
        status: AutomationRunStatus,
        created_at_unix_ms: i64,
    ) -> Result<(), PortError> {
        let journal_id = JournalEntryId::new(format!(
            "journal-automation-{}-{created_at_unix_ms}",
            input.source_id
        ))
        .map_err(|e| PortError::Validation(e.to_string()))?;
        let entry_status = match status {
            AutomationRunStatus::Succeeded | AutomationRunStatus::Skipped => {
                JournalEntryStatus::Success
            }
            AutomationRunStatus::Failed => JournalEntryStatus::Error,
        };
        let project_id = input
            .project_id
            .as_ref()
            .map(|raw| ProjectId::new(raw.clone()))
            .transpose()
            .map_err(|e| PortError::Validation(e.to_string()))?;
        let card_id = input
            .card_id
            .as_ref()
            .map(|raw| CardId::new(raw.clone()))
            .transpose()
            .map_err(|e| PortError::Validation(e.to_string()))?;
        let redactor = redactor_from_vault_metadata(self.secret_metadata).await?;
        let title = redact_optional(
            &redactor,
            &format!("automation ({}): {summary}", input.action_kind.as_str()),
        );
        let output_summary = redact_optional(&redactor, summary);
        let record = JournalEntryRecord {
            id: journal_id,
            source: JournalSource::Activity,
            actor_kind: JournalActorKind::Agent,
            actor_name: "automation".into(),
            command_or_title: title,
            working_directory: String::new(),
            git_branch: None,
            cli_provider: None,
            scope: None,
            project_id,
            card_id,
            terminal_id: None,
            agent_profile_id: None,
            stage: None,
            status: entry_status,
            exit_code: None,
            duration_ms: None,
            cost_usd: None,
            cost_usd_micros: None,
            input_tokens: None,
            output_tokens: None,
            cache_read_tokens: None,
            output_summary: Some(output_summary),
            created_at_unix_ms,
        };
        let _ = self.journal.record(record).await?;
        Ok(())
    }
}
