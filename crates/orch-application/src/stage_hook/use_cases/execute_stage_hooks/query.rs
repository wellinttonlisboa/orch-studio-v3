//! Execute stage hooks query.

use orch_domain::HookTiming;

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
