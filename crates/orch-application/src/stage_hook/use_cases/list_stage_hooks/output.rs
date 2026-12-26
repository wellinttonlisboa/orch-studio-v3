//! List stage hooks output.

use orch_domain::StageHook;

/// Listed stage hooks.
pub struct ListStageHooksOutput {
    /// Matching hook configurations.
    pub hooks: Vec<StageHook>,
}
