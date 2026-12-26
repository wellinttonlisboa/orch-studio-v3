//! [`StageHookCreateParams`] for constructing stage hooks.

use crate::board::CardJourneyStep;

use super::hook_timing::HookTiming;
use super::stage_hook_id::StageHookId;

/// Validated inputs for [`super::hook_definition::StageHook::new`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StageHookCreateParams {
    /// Hook id.
    pub id: StageHookId,
    /// Optional project scope.
    pub project_id: Option<String>,
    /// Journey stage.
    pub stage: CardJourneyStep,
    /// Pre/post timing.
    pub timing: HookTiming,
    /// Display name.
    pub name: String,
    /// Shell command.
    pub command: String,
    /// Timeout seconds.
    pub timeout_secs: u64,
    /// Fail-closed flag.
    pub fail_closed: bool,
    /// Enabled flag.
    pub enabled: bool,
}
