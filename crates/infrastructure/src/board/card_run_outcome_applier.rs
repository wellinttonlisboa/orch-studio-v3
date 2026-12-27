//! Applies agent CLI output to board state, questions, artifacts, and journal.

use std::sync::Arc;

use application::agent_run::ports::{AgentRunOutcome, AgentRunOutcomeApplier};
use application::board::ports::{BoardRepository, CardArtifactStore};
use application::flow::ports::AgentQuestionRepository;
use application::journal::ports::JournalEntryRepository;
use application::journal::use_cases::record_journal_entry::{
    JournalWriteDeps, record_with_redaction,
};
use application::settings::ports::UsagePrivacySettingsRepository;
use application::shared::ports::{Clock, PortError, domain_unix_ms};
use application::shared::unique_entity_id::unique_entity_id;
use application::vault::ports::VaultSecretRedactionSourcePort;
use async_trait::async_trait;
use domain::{
    ActivityText, AgentItemKind, AgentQuestion, AgentQuestionId, AgentRunOwner, AgentRunRecord,
    AgentRunStatus, CardStage, JournalActorKind, JournalEntryId, JournalEntryRecord,
    JournalEntryStatus, JournalSource,
};

use super::agent_run_response::{parse_artifact_blocks, parse_questions_blocks};

/// Persists agent run side effects through application ports.
pub struct CardRunOutcomeApplier {
    boards: Arc<dyn BoardRepository>,
    artifacts: Arc<dyn CardArtifactStore>,
    questions: Arc<dyn AgentQuestionRepository>,
    journal: Arc<dyn JournalEntryRepository>,
    usage_privacy: Arc<dyn UsagePrivacySettingsRepository>,
    vault_redaction: Arc<dyn VaultSecretRedactionSourcePort>,
    clock: Arc<dyn Clock>,
}

impl CardRunOutcomeApplier {
    /// Wires repositories used when a run completes.
    #[must_use]
    pub fn new(
        boards: Arc<dyn BoardRepository>,
        artifacts: Arc<dyn CardArtifactStore>,
        questions: Arc<dyn AgentQuestionRepository>,
        journal: Arc<dyn JournalEntryRepository>,
        usage_privacy: Arc<dyn UsagePrivacySettingsRepository>,
        vault_redaction: Arc<dyn VaultSecretRedactionSourcePort>,
        clock: Arc<dyn Clock>,
    ) -> Self {
        Self { boards, artifacts, questions, journal, usage_privacy, vault_redaction, clock }
    }
}

fn truncate_summary_chars(text: &str, max_chars: usize) -> String {
    let char_count = text.chars().count();
    if char_count <= max_chars {
        return text.to_owned();
    }
    let prefix: String = text.chars().take(max_chars).collect();
    format!("{prefix}…")
}

/// Why the run failed, in the words of the program when it said something, or what the agent said.
fn summary_of(record: &AgentRunRecord, agent_text: &str) -> Option<ActivityText> {
    let short = |words: &str| ActivityText::Written(truncate_summary_chars(words, 280));
    if let Some(failure) = &record.failure {
        let told = failure_text(record).map(short);
        return told.or_else(|| {
            Some(ActivityText::message(&failure.code).with("subject", &failure.subject))
        });
    }
    (!agent_text.is_empty()).then(|| short(agent_text))
}

/// What the program said about its failure.
fn failure_text(record: &AgentRunRecord) -> Option<&str> {
    record.failure.as_ref()?;
    record.log.items.iter().rev().find_map(|item| match &item.kind {
        AgentItemKind::Error { message } => Some(message.as_str()),
        _ => None,
    })
}

fn signed(number: u64) -> i64 {
    i64::try_from(number).unwrap_or(i64::MAX)
}

#[async_trait]
impl AgentRunOutcomeApplier for CardRunOutcomeApplier {
    async fn apply(&self, outcome: &AgentRunOutcome) -> Result<(), PortError> {
        let AgentRunOutcome { project_id, record } = outcome;
        let (run, usage) = (&record.snapshot, record.log.usage);
        let AgentRunOwner::Card(card_id) = run.owner() else { return Ok(()) };
        let stage = run.stage().map_or("", CardStage::as_str);
        let agent_text = record.log.answer_text();
        let parsed_questions = parse_questions_blocks(&agent_text).unwrap_or_default();
        let artifacts = parse_artifact_blocks(&agent_text);

        let now = domain_unix_ms(self.clock.as_ref())?;
        for parsed in &parsed_questions {
            let id = AgentQuestionId::new(unique_entity_id("question", now))
                .map_err(PortError::rejected)?;
            let question = AgentQuestion::new_open(
                id,
                card_id.clone(),
                parsed.prompt.clone(),
                parsed.choices.clone(),
                true,
                now,
            )
            .map_err(PortError::rejected)?;
            self.questions.save(project_id, &question).await?;
        }

        let board = self.boards.load(project_id).await?;
        let card = board.card(card_id).ok_or_else(|| PortError::missing("card.not_found", ""))?;
        for artifact in artifacts {
            self.artifacts
                .write(project_id, card, &artifact.relative_path, &artifact.content)
                .await?;
        }

        let failed = run.status() == AgentRunStatus::Failed;

        let finished_at = run.finished_at_unix_ms().unwrap_or_else(|| run.started_at_unix_ms());
        let duration_ms = finished_at.saturating_sub(run.started_at_unix_ms());
        let journal_status =
            if failed { JournalEntryStatus::Error } else { JournalEntryStatus::Success };
        let entry = JournalEntryRecord {
            id: JournalEntryId::new(format!("journal-stage-{}", run.id().as_str()))
                .map_err(PortError::rejected)?,
            source: JournalSource::Activity,
            actor_kind: JournalActorKind::Agent,
            actor_name: run.provider_slug().to_owned(),
            command_or_title: ActivityText::message("activity.card_run").with("stage", stage),
            working_directory: String::new(),
            git_branch: None,
            cli_provider: None,
            scope: None,
            project_id: Some(project_id.clone()),
            card_id: Some(card.id().clone()),
            terminal_id: None,
            agent_profile_id: None,
            stage: run.stage(),
            status: journal_status,
            exit_code: if failed { Some(1) } else { Some(0) },
            duration_ms: Some(signed(duration_ms)),
            cost_usd: usage.cost_usd,
            cost_usd_micros: None,
            input_tokens: usage.input_tokens.map(signed),
            output_tokens: usage.output_tokens.map(signed),
            cache_read_tokens: usage.cached_input_tokens.map(signed),
            output_summary: summary_of(record, &agent_text),
            created_at_unix_ms: signed(finished_at),
        };
        let deps = JournalWriteDeps::new(
            self.journal.as_ref(),
            self.usage_privacy.as_ref(),
            self.vault_redaction.as_ref(),
        );
        let _ = record_with_redaction(&deps, entry).await?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::truncate_summary_chars;

    #[test]
    fn truncate_summary_respects_utf8_char_boundaries() {
        let pt = "ção ".repeat(71);
        assert!(pt.chars().count() > 280);
        assert!(pt.len() > 280);
        let summary = truncate_summary_chars(&pt, 280);
        assert!(summary.ends_with('…'));
        let body = summary.trim_end_matches('…');
        assert_eq!(body.chars().count(), 280);
        assert!(std::str::from_utf8(body.as_bytes()).is_ok());
    }
}
