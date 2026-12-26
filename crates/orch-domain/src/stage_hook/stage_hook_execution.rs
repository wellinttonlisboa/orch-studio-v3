//! [`StageHookExecution`] recorded hook run.

use crate::board::{CardId, CardJourneyStep};

use super::error::StageHookError;
use super::hook_timing::HookTiming;
use super::stage_hook_execution_create_params::StageHookExecutionCreateParams;
use super::stage_hook_id::StageHookId;

/// Persisted result of executing one stage hook for a card.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StageHookExecution {
    hook_id: StageHookId,
    card_id: CardId,
    stage: CardJourneyStep,
    timing: HookTiming,
    exit_code: i32,
    stdout_excerpt: String,
    stderr_excerpt: String,
    duration_ms: i64,
    succeeded: bool,
    executed_at_unix_ms: i64,
}

impl StageHookExecution {
    /// Constructs an execution record with validated excerpts.
    pub fn new(params: StageHookExecutionCreateParams) -> Result<Self, StageHookError> {
        if params.stdout_excerpt.len() > 4_096 || params.stderr_excerpt.len() > 4_096 {
            return Err(StageHookError::InvalidExecution("excerpt too long".into()));
        }
        if params.duration_ms < 0 || params.executed_at_unix_ms < 0 {
            return Err(StageHookError::InvalidExecution("negative timestamp".into()));
        }
        Ok(Self {
            hook_id: params.hook_id,
            card_id: params.card_id,
            stage: params.stage,
            timing: params.timing,
            exit_code: params.exit_code,
            stdout_excerpt: params.stdout_excerpt,
            stderr_excerpt: params.stderr_excerpt,
            duration_ms: params.duration_ms,
            succeeded: params.succeeded,
            executed_at_unix_ms: params.executed_at_unix_ms,
        })
    }

    /// Hook id that was executed.
    #[must_use]
    pub fn hook_id(&self) -> &StageHookId {
        &self.hook_id
    }

    /// Card id.
    #[must_use]
    pub fn card_id(&self) -> &CardId {
        &self.card_id
    }

    /// Journey stage.
    #[must_use]
    pub const fn stage(&self) -> CardJourneyStep {
        self.stage
    }

    /// Pre-stage or post-stage timing.
    #[must_use]
    pub const fn timing(&self) -> HookTiming {
        self.timing
    }

    /// Process exit code, or `-1` when timed out.
    #[must_use]
    pub const fn exit_code(&self) -> i32 {
        self.exit_code
    }

    /// Truncated stdout excerpt.
    #[must_use]
    pub fn stdout_excerpt(&self) -> &str {
        &self.stdout_excerpt
    }

    /// Truncated stderr excerpt.
    #[must_use]
    pub fn stderr_excerpt(&self) -> &str {
        &self.stderr_excerpt
    }

    /// Wall-clock duration in milliseconds.
    #[must_use]
    pub const fn duration_ms(&self) -> i64 {
        self.duration_ms
    }

    /// Whether the hook command succeeded.
    #[must_use]
    pub const fn succeeded(&self) -> bool {
        self.succeeded
    }

    /// Execution timestamp (Unix ms).
    #[must_use]
    pub const fn executed_at_unix_ms(&self) -> i64 {
        self.executed_at_unix_ms
    }
}
