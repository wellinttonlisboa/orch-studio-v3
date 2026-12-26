//! Applies agent CLI output to board state, questions, artifacts, and journal.

use std::sync::Arc;

use async_trait::async_trait;
use orch_application::board::ports::{
    AgentRunOutcome, AgentRunOutcomeApplier, BoardRepository, CardArtifactStore,
};
use orch_application::flow::ports::AgentQuestionRepository;
use orch_application::journal::ports::JournalEntryRepository;
use orch_application::journal::use_cases::record_journal_entry::{
    JournalWriteDeps, record_with_redaction,
};
use orch_application::settings::ports::UsagePrivacySettingsRepository;
use orch_application::shared::ports::{Clock, PortError, domain_unix_ms};
use orch_application::shared::unique_entity_id::flow_entity_id;
use orch_application::vault::ports::VaultSecretRedactionSourcePort;
use orch_domain::{
    AgentQuestion, AgentQuestionId, AgentRunStatus, CardJourneyStep, CardStatus, JournalActorKind,
    JournalEntryId, JournalEntryRecord, JournalEntryStatus, JournalSource,
};

use super::agent_run_response::{
    parse_claude_json_response, parse_orch_artifact_blocks, parse_orch_questions_blocks,
};

/// Persists agent run side effects through application ports.
pub struct DefaultAgentRunOutcomeApplier {
    boards: Arc<dyn BoardRepository>,
    artifacts: Arc<dyn CardArtifactStore>,
    questions: Arc<dyn AgentQuestionRepository>,
    journal: Arc<dyn JournalEntryRepository>,
    usage_privacy: Arc<dyn UsagePrivacySettingsRepository>,
    vault_redaction: Arc<dyn VaultSecretRedactionSourcePort>,
    clock: Arc<dyn Clock>,
}

impl DefaultAgentRunOutcomeApplier {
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

    fn resolve_agent_text(
        provider_slug: &str,
        stdout: &str,
        metrics: &mut (u64, u64, f64),
    ) -> String {
        if (provider_slug == "claude_code" || provider_slug == "cursor_cli")
            && let Some(parsed) = parse_claude_json_response(stdout)
        {
            metrics.0 = parsed.input_tokens;
            metrics.1 = parsed.output_tokens;
            metrics.2 = parsed.total_cost_usd;
            return parsed.result_text;
        }
        stdout.to_owned()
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

#[async_trait]
impl AgentRunOutcomeApplier for DefaultAgentRunOutcomeApplier {
    async fn apply(&self, outcome: AgentRunOutcome) -> Result<(), PortError> {
        let mut metrics = (outcome.input_tokens, outcome.output_tokens, outcome.estimated_cost_usd);
        let agent_text =
            Self::resolve_agent_text(&outcome.provider_slug, &outcome.stdout, &mut metrics);
        let parsed_questions = parse_orch_questions_blocks(&agent_text).unwrap_or_default();
        let artifacts = parse_orch_artifact_blocks(&agent_text);

        let now = domain_unix_ms(self.clock.as_ref())?;
        for parsed in &parsed_questions {
            let id = AgentQuestionId::new(flow_entity_id("question", now))
                .map_err(|e| PortError::Validation(e.to_string()))?;
            let question = AgentQuestion::new_open(
                id,
                outcome.card.id().clone(),
                parsed.prompt.clone(),
                parsed.choices.clone(),
                true,
                now,
            )
            .map_err(|e| PortError::Validation(e.to_string()))?;
            self.questions.save(&outcome.project_id, &question).await?;
        }

        let mut edit = self.boards.edit(&outcome.project_id).await?;
        let card = edit
            .board_mut()
            .card(&outcome.card.id().clone())
            .ok_or_else(|| PortError::Validation("card not found".to_owned()))?
            .clone();
        for artifact in artifacts {
            self.artifacts
                .write(&outcome.project_id, &card, &artifact.relative_path, &artifact.content)
                .await?;
        }

        let created_open = !parsed_questions.is_empty();
        let failed = outcome.terminal_status == AgentRunStatus::Failed;
        let target_status = if failed || created_open {
            CardStatus::WithYou
        } else if outcome.terminal_status == AgentRunStatus::Completed {
            CardStatus::Waiting
        } else {
            CardStatus::WithYou
        };

        if let Some(card_mut) = edit.board_mut().card_mut(outcome.card.id())
            && card_mut.status() == CardStatus::WithAgent
        {
            let _ = card_mut.transition_to(target_status);
        }
        edit.save().await?;

        let duration_ms =
            i64::try_from(outcome.finished_at_unix_ms.saturating_sub(outcome.started_at_unix_ms))
                .unwrap_or(i64::MAX);
        let stage = CardJourneyStep::from_card_phase(outcome.phase);
        let journal_status =
            if failed { JournalEntryStatus::Error } else { JournalEntryStatus::Success };
        let summary = outcome.failure_message.clone().or_else(|| {
            if agent_text.is_empty() {
                None
            } else {
                Some(truncate_summary_chars(&agent_text, 280))
            }
        });
        let record = JournalEntryRecord {
            id: JournalEntryId::new(format!("journal-phase-{}", outcome.run_id.as_str()))
                .map_err(|e| PortError::Validation(e.to_string()))?,
            source: JournalSource::Activity,
            actor_kind: JournalActorKind::Agent,
            actor_name: outcome.provider_slug.clone(),
            command_or_title: format!("card phase {}", outcome.phase.as_str()),
            working_directory: String::new(),
            git_branch: None,
            cli_provider: None,
            scope: None,
            project_id: Some(outcome.project_id.clone()),
            card_id: Some(outcome.card.id().clone()),
            terminal_id: None,
            agent_profile_id: None,
            stage: Some(stage),
            status: journal_status,
            exit_code: if failed { Some(1) } else { Some(0) },
            duration_ms: Some(duration_ms),
            cost_usd: Some(metrics.2),
            cost_usd_micros: None,
            input_tokens: Some(i64::try_from(metrics.0).unwrap_or(i64::MAX)),
            output_tokens: Some(i64::try_from(metrics.1).unwrap_or(i64::MAX)),
            cache_read_tokens: None,
            output_summary: summary,
            created_at_unix_ms: i64::try_from(outcome.finished_at_unix_ms).unwrap_or(i64::MAX),
        };
        let deps = JournalWriteDeps::new(
            self.journal.as_ref(),
            self.usage_privacy.as_ref(),
            self.vault_redaction.as_ref(),
        );
        let _ = record_with_redaction(&deps, record).await?;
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
