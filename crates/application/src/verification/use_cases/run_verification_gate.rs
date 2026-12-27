//! [`RunVerificationGateHandler`] — bounded verification loop.

use crate::journal::use_cases::record_journal_entry::{JournalWriteDeps, record_with_redaction};
use crate::project::ports::ProjectRepository;
use crate::shared::ports::{Clock, PortError};
use crate::verification::ports::{
    VerificationGateRepository, VerificationRunRepository, VerificationRunnerPort,
};
use crate::worktree::ports::WorktreeMetadataRepository;
use crate::worktree::resolve_card_command_working_directory;
use domain::{
    ActivityText, CardId, GateAttempt, GateOutcome, JournalActorKind, JournalEntryId,
    JournalEntryRecord, JournalEntryStatus, JournalSource, ProjectId, VerificationRun,
    VerificationRunCreateParams, VerificationRunId, resolve_loop_outcome,
};

/// Input for running one verification gate on a card.
pub struct RunVerificationGateQuery {
    /// Owning project id token.
    pub project_id: String,
    /// Target card id token.
    pub card_id: String,
    /// Gate id token to execute.
    pub gate_id: String,
}

/// Result of a verification gate run.
pub struct RunVerificationGateOutput {
    /// Persisted run record.
    pub run: VerificationRun,
}

/// Inputs for recording a verification gate journal activity.
pub(super) struct JournalActivityWrite {
    pub project_id: ProjectId,
    pub card_id: CardId,
    pub gate_name: String,
    pub working_directory: String,
    pub outcome: GateOutcome,
    pub duration_ms: i64,
    pub created_at_unix_ms: i64,
    pub run_id: String,
}

/// Runs a verification gate for a card.
pub struct RunVerificationGateHandler<'a> {
    gates: &'a dyn VerificationGateRepository,
    runs: &'a dyn VerificationRunRepository,
    runner: &'a dyn VerificationRunnerPort,
    journal_write: JournalWriteDeps<'a>,
    projects: &'a dyn ProjectRepository,
    worktrees: &'a dyn WorktreeMetadataRepository,
    clock: &'a dyn Clock,
}

impl<'a> RunVerificationGateHandler<'a> {
    /// Creates the handler.
    #[must_use]
    pub const fn new(
        gates: &'a dyn VerificationGateRepository,
        runs: &'a dyn VerificationRunRepository,
        runner: &'a dyn VerificationRunnerPort,
        journal_write: JournalWriteDeps<'a>,
        projects: &'a dyn ProjectRepository,
        worktrees: &'a dyn WorktreeMetadataRepository,
        clock: &'a dyn Clock,
    ) -> Self {
        Self { gates, runs, runner, journal_write, projects, worktrees, clock }
    }

    /// Executes the gate loop and returns the persisted run.
    pub async fn handle(
        &self,
        query: RunVerificationGateQuery,
    ) -> Result<RunVerificationGateOutput, PortError> {
        let project_id = ProjectId::new(query.project_id).map_err(PortError::rejected)?;
        let card_id = CardId::new(query.card_id).map_err(PortError::rejected)?;
        let gate_id =
            domain::VerificationGateId::new(query.gate_id).map_err(PortError::rejected)?;
        let gate = self
            .gates
            .get(&project_id, &gate_id)
            .await?
            .ok_or_else(|| PortError::missing("verification.gate_not_found", ""))?;
        if !gate.enabled() {
            return Err(PortError::invalid("verification.gate_disabled", ""));
        }
        if !gate.confirmed() {
            return Err(PortError::Refused {
                code: "command.not_confirmed",
                subject: gate.name().to_owned(),
            });
        }
        let working_directory = resolve_card_command_working_directory(
            self.projects,
            self.worktrees,
            &project_id,
            &card_id,
        )
        .await?;
        let started_at = i64::try_from(self.clock.unix_millis())
            .map_err(|_| PortError::Io("clock out of range".to_owned()))?;
        let run_id = VerificationRunId::new(format!("vrun-{started_at}-{}", gate.id().as_str()))
            .map_err(PortError::rejected)?;
        let limits = gate.stop_limits();
        let mut attempts: Vec<GateAttempt> = Vec::new();
        let final_outcome = loop {
            if attempts.len() >= limits.max_attempts() as usize {
                break GateOutcome::CapReached;
            }
            let attempt_number = (attempts.len() as u32).saturating_add(1);
            let command_result = self
                .runner
                .run_command(&working_directory, gate.command(), limits.timeout_secs())
                .await?;
            let timed_out = command_result.timed_out;
            let passed = !timed_out && command_result.exit_code == 0;
            let attempt_outcome = if timed_out {
                GateOutcome::TimedOut
            } else if passed {
                GateOutcome::Passed
            } else {
                GateOutcome::Failed
            };
            let summary = if command_result.stderr.is_empty() {
                command_result.stdout.clone()
            } else {
                format!("{}\n{}", command_result.stdout, command_result.stderr)
            };
            let summary_excerpt = truncate_summary(&summary);
            let attempt = GateAttempt::new(
                attempt_number,
                if timed_out { -1 } else { command_result.exit_code },
                command_result.output_hash,
                summary_excerpt,
                command_result.duration_ms,
                passed,
                attempt_outcome,
            )
            .map_err(PortError::rejected)?;
            attempts.push(attempt);
            if let Some(outcome) = resolve_loop_outcome(&attempts, limits) {
                break outcome;
            }
        };

        let finished_at = i64::try_from(self.clock.unix_millis())
            .map_err(|_| PortError::Io("clock out of range".to_owned()))?;
        let run = VerificationRun::new(VerificationRunCreateParams {
            run_id,
            card_id: card_id.clone(),
            gate_id,
            stage: gate.stage(),
            attempts,
            outcome: final_outcome,
            started_at_unix_ms: started_at,
            finished_at_unix_ms: finished_at,
        })
        .map_err(PortError::rejected)?;
        self.runs.save(&project_id, &run).await?;
        record_journal(
            &self.journal_write,
            JournalActivityWrite {
                project_id,
                card_id,
                gate_name: gate.name().to_owned(),
                working_directory,
                outcome: final_outcome,
                duration_ms: finished_at.saturating_sub(started_at),
                created_at_unix_ms: finished_at,
                run_id: run.run_id().as_str().to_owned(),
            },
        )
        .await?;
        Ok(RunVerificationGateOutput { run })
    }
}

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

async fn record_journal(
    journal_write: &JournalWriteDeps<'_>,
    write: JournalActivityWrite,
) -> Result<(), PortError> {
    let id = JournalEntryId::new(format!("journal-verify-{}", write.run_id))
        .map_err(PortError::rejected)?;
    let status = if write.outcome == GateOutcome::Passed {
        JournalEntryStatus::Success
    } else {
        JournalEntryStatus::Error
    };
    let record = JournalEntryRecord {
        id,
        source: JournalSource::Activity,
        actor_kind: JournalActorKind::Agent,
        actor_name: "verification-gate".into(),
        command_or_title: ActivityText::message("activity.verification")
            .with("name", &write.gate_name),
        working_directory: write.working_directory,
        git_branch: None,
        cli_provider: None,
        scope: None,
        project_id: Some(write.project_id),
        card_id: Some(write.card_id),
        terminal_id: None,
        agent_profile_id: None,
        stage: None,
        status,
        exit_code: None,
        duration_ms: Some(write.duration_ms),
        cost_usd: None,
        cost_usd_micros: None,
        input_tokens: None,
        output_tokens: None,
        cache_read_tokens: None,
        output_summary: Some(
            ActivityText::message("activity.outcome").with("outcome", write.outcome.as_str()),
        ),
        created_at_unix_ms: write.created_at_unix_ms,
    };
    record_with_redaction(journal_write, record).await?;
    Ok(())
}
