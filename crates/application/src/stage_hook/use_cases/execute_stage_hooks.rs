//! [`ExecuteStageHooksHandler`].

use crate::journal::use_cases::record_journal_entry::{JournalWriteDeps, record_with_redaction};
use crate::project::ports::ProjectRepository;
use crate::shared::ports::{Clock, PortError};
use crate::stage_hook::ports::{
    StageHookExecutionRepository, StageHookRepository, StageHookRunnerPort,
};
use crate::worktree::ports::WorktreeMetadataRepository;
use crate::worktree::resolve_card_command_working_directory;
use domain::{
    ActivityText, CardId, CardStage, HookTiming, JournalActorKind, JournalEntryId,
    JournalEntryRecord, JournalEntryStatus, JournalSource, ProjectId, StageHook,
    StageHookExecution, StageHookExecutionCreateParams, pre_stage_transition_blocked,
};

/// Input for running stage hooks on a card transition.
pub struct ExecuteStageHooksQuery {
    /// Owning project id token.
    pub project_id: String,
    /// Target card id token.
    pub card_id: String,
    /// Journey stage token.
    pub stage: String,
    /// Pre or post transition timing.
    pub timing: HookTiming,
}

/// Result of running stage hooks.
pub struct ExecuteStageHooksOutput {
    /// Recorded hook executions.
    pub executions: Vec<StageHookExecution>,
}

pub(super) struct HookJournalWrite {
    pub project_id: ProjectId,
    pub card_id: CardId,
    pub stage: CardStage,
    pub hook_name: String,
    pub timing: HookTiming,
    pub succeeded: bool,
    pub duration_ms: i64,
    pub created_at_unix_ms: i64,
    pub hook_id: String,
}

/// Runs stage hooks for a card at a journey transition.
pub struct ExecuteStageHooksHandler<'a> {
    hooks: &'a dyn StageHookRepository,
    executions: &'a dyn StageHookExecutionRepository,
    runner: &'a dyn StageHookRunnerPort,
    journal_write: JournalWriteDeps<'a>,
    projects: &'a dyn ProjectRepository,
    worktrees: &'a dyn WorktreeMetadataRepository,
    clock: &'a dyn Clock,
}

impl<'a> ExecuteStageHooksHandler<'a> {
    /// Creates the handler.
    #[must_use]
    pub const fn new(
        hooks: &'a dyn StageHookRepository,
        executions: &'a dyn StageHookExecutionRepository,
        runner: &'a dyn StageHookRunnerPort,
        journal_write: JournalWriteDeps<'a>,
        projects: &'a dyn ProjectRepository,
        worktrees: &'a dyn WorktreeMetadataRepository,
        clock: &'a dyn Clock,
    ) -> Self {
        Self { hooks, executions, runner, journal_write, projects, worktrees, clock }
    }

    /// Executes matching hooks and returns persisted executions.
    pub async fn handle(
        &self,
        query: ExecuteStageHooksQuery,
    ) -> Result<ExecuteStageHooksOutput, PortError> {
        let project_id = ProjectId::new(query.project_id.clone()).map_err(PortError::rejected)?;
        let card_id = CardId::new(query.card_id.clone()).map_err(PortError::rejected)?;
        let stage = CardStage::from_work_token(&query.stage)
            .ok_or_else(|| PortError::invalid("request.invalid_value", query.stage.clone()))?;
        let hook_defs = self
            .hooks
            .list(Some(&project_id), Some(stage), Some(query.timing))
            .await?
            .into_iter()
            .filter(StageHook::enabled)
            .collect::<Vec<_>>();
        let waits = |hook: &&StageHook| !hook.confirmed();
        // One that may stop the stage cannot be passed over in silence.
        if query.timing == HookTiming::PreStage
            && let Some(hook) = hook_defs.iter().filter(waits).find(|hook| hook.fail_closed())
        {
            return Err(PortError::Refused {
                code: "command.not_confirmed",
                subject: hook.name().to_owned(),
            });
        }
        let hook_defs: Vec<_> = hook_defs.into_iter().filter(StageHook::confirmed).collect();
        if hook_defs.is_empty() {
            return Ok(ExecuteStageHooksOutput { executions: Vec::new() });
        }
        let working_directory = resolve_card_command_working_directory(
            self.projects,
            self.worktrees,
            &project_id,
            &card_id,
        )
        .await?;
        let mut recorded = Vec::with_capacity(hook_defs.len());
        for hook in &hook_defs {
            let started = i64::try_from(self.clock.unix_millis())
                .map_err(|_| PortError::Io("clock out of range".to_owned()))?;
            let result = self
                .runner
                .run_command(&working_directory, hook.command(), hook.timeout_secs())
                .await?;
            let finished = i64::try_from(self.clock.unix_millis())
                .map_err(|_| PortError::Io("clock out of range".to_owned()))?;
            let succeeded = !result.timed_out && result.exit_code == 0;
            let execution = StageHookExecution::new(StageHookExecutionCreateParams {
                hook_id: hook.id().clone(),
                card_id: card_id.clone(),
                stage,
                timing: query.timing,
                exit_code: if result.timed_out { -1 } else { result.exit_code },
                stdout_excerpt: truncate(&result.stdout),
                stderr_excerpt: truncate(&result.stderr),
                duration_ms: finished.saturating_sub(started),
                succeeded,
                executed_at_unix_ms: finished,
            })
            .map_err(PortError::rejected)?;
            self.executions.record(&project_id, &execution).await?;
            record_hook_journal(
                &self.journal_write,
                HookJournalWrite {
                    project_id: project_id.clone(),
                    card_id: card_id.clone(),
                    stage,
                    hook_name: hook.name().to_owned(),
                    timing: query.timing,
                    succeeded,
                    duration_ms: finished.saturating_sub(started),
                    created_at_unix_ms: finished,
                    hook_id: hook.id().as_str().to_owned(),
                },
            )
            .await?;
            recorded.push(execution);
        }
        if query.timing == HookTiming::PreStage
            && pre_stage_transition_blocked(&hook_defs, &recorded)
        {
            return Err(PortError::invalid("stage_hook.blocked", ""));
        }
        Ok(ExecuteStageHooksOutput { executions: recorded })
    }
}

fn truncate(text: &str) -> String {
    const LIMIT: usize = 500;
    if text.len() <= LIMIT {
        return text.to_owned();
    }
    let end = text.floor_char_boundary(LIMIT);
    let mut cut = text[..end].to_owned();
    cut.push('…');
    cut
}

async fn record_hook_journal(
    journal_write: &JournalWriteDeps<'_>,
    write: HookJournalWrite,
) -> Result<(), PortError> {
    let id =
        JournalEntryId::new(format!("journal-hook-{}-{}", write.hook_id, write.created_at_unix_ms))
            .map_err(PortError::rejected)?;
    let status =
        if write.succeeded { JournalEntryStatus::Success } else { JournalEntryStatus::Error };
    let record = JournalEntryRecord {
        id,
        source: JournalSource::Activity,
        actor_kind: JournalActorKind::Agent,
        actor_name: "stage-hook".into(),
        command_or_title: ActivityText::message("activity.stage_hook")
            .with("timing", write.timing.as_str())
            .with("name", &write.hook_name),
        working_directory: String::new(),
        git_branch: None,
        cli_provider: None,
        scope: None,
        project_id: Some(write.project_id),
        card_id: Some(write.card_id),
        terminal_id: None,
        agent_profile_id: None,
        stage: Some(write.stage),
        status,
        exit_code: None,
        duration_ms: Some(write.duration_ms),
        cost_usd: None,
        cost_usd_micros: None,
        input_tokens: None,
        output_tokens: None,
        cache_read_tokens: None,
        output_summary: None,
        created_at_unix_ms: write.created_at_unix_ms,
    };
    record_with_redaction(journal_write, record).await?;
    Ok(())
}
