//! Query input for the use case.
use orch_domain::AssistedExitPlan;

/// Assisted exit readiness plan without side effects.
pub struct PlanAssistedExitOutput {
    /// Plan.
    pub plan: AssistedExitPlan,
}
