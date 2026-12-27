//! [`StageHook`] aggregate.

use crate::board::CardStage;

use super::error::StageHookError;
use super::hook_timing::HookTiming;
use super::stage_hook_create_params::StageHookCreateParams;
use super::stage_hook_id::StageHookId;

/// Configured shell hook for a journey stage (global or project scope).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StageHook {
    id: StageHookId,
    project_id: Option<String>,
    stage: CardStage,
    timing: HookTiming,
    name: String,
    command: String,
    timeout_secs: u64,
    fail_closed: bool,
    enabled: bool,
    confirmed: bool,
}

impl StageHook {
    /// Constructs a hook with validated fields.
    pub fn new(params: StageHookCreateParams) -> Result<Self, StageHookError> {
        if params.name.trim().is_empty() || params.name.len() > 120 {
            return Err(StageHookError::InvalidHook("name".into()));
        }
        if params.command.trim().is_empty() || params.command.len() > 8_192 {
            return Err(StageHookError::InvalidHook("command".into()));
        }
        if params.timeout_secs < 5 {
            return Err(StageHookError::InvalidHook("timeout_secs".into()));
        }
        if let Some(pid) = params.project_id.as_ref()
            && pid.trim().is_empty()
        {
            return Err(StageHookError::InvalidHook("project_id".into()));
        }
        Ok(Self {
            id: params.id,
            project_id: params.project_id,
            stage: params.stage,
            timing: params.timing,
            name: params.name,
            command: params.command,
            timeout_secs: params.timeout_secs,
            fail_closed: params.fail_closed,
            enabled: params.enabled,
            confirmed: params.confirmed,
        })
    }

    /// Hook id.
    #[must_use]
    pub fn id(&self) -> &StageHookId {
        &self.id
    }

    /// `None` for global hooks; otherwise the owning project id token.
    #[must_use]
    pub fn project_id(&self) -> Option<&str> {
        self.project_id.as_deref()
    }

    /// Journey stage bound to this hook.
    #[must_use]
    pub const fn stage(&self) -> CardStage {
        self.stage
    }

    /// Pre-stage or post-stage timing.
    #[must_use]
    pub const fn timing(&self) -> HookTiming {
        self.timing
    }

    /// Display name.
    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Shell command to execute.
    #[must_use]
    pub fn command(&self) -> &str {
        &self.command
    }

    /// Per-invocation timeout in seconds.
    #[must_use]
    pub const fn timeout_secs(&self) -> u64 {
        self.timeout_secs
    }

    /// When true, a failed run blocks pre-stage transitions.
    #[must_use]
    pub const fn fail_closed(&self) -> bool {
        self.fail_closed
    }

    /// Whether the hook is active.
    #[must_use]
    pub const fn enabled(&self) -> bool {
        self.enabled
    }

    /// Whether a person of this computer let the command run. One that arrives with the repository
    /// waits for that.
    #[must_use]
    pub const fn confirmed(&self) -> bool {
        self.confirmed
    }
}
