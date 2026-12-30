//! [`PlannedContract`].

use domain::{ExecutionPlan, SharedContract};

/// What the planning agent produced.
#[derive(Debug, Clone)]
pub struct PlannedContract {
    /// Artifacts.
    pub contracts: Vec<SharedContract>,
    /// Execution plan.
    pub plan: ExecutionPlan,
}
