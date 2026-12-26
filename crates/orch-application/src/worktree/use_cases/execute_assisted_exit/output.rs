//! Query input for the use case.
use orch_domain::AssistedExitPlan;

/// Assisted exit result including PR URL or blockers.
pub struct ExecuteAssistedExitOutput {
    /// Plan.
    pub plan: AssistedExitPlan,
}
