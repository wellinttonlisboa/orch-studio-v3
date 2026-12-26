//! Slice DTO.
#![allow(missing_docs)]
use orch_domain::AssistedExitPlan;

pub struct PlanAssistedExitOutput {
    /// Use-case field `plan`.
    pub plan: AssistedExitPlan,
}
