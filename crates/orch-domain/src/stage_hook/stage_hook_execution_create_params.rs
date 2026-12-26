//! [`StageHookExecutionCreateParams`].

use crate::board::{CardId, CardJourneyStep};

use super::hook_timing::HookTiming;
use super::stage_hook_id::StageHookId;

/// Inputs for [`super::StageHookExecution::new`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StageHookExecutionCreateParams {
    /// Hook id.
    pub hook_id: StageHookId,
    /// Card id.
    pub card_id: CardId,
    /// Journey stage.
    pub stage: CardJourneyStep,
    /// Timing.
    pub timing: HookTiming,
    /// Exit code.
    pub exit_code: i32,
    /// Stdout excerpt.
    pub stdout_excerpt: String,
    /// Stderr excerpt.
    pub stderr_excerpt: String,
    /// Duration ms.
    pub duration_ms: i64,
    /// Succeeded flag.
    pub succeeded: bool,
    /// Executed at Unix ms.
    pub executed_at_unix_ms: i64,
}
