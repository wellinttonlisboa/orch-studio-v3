//! [`RunScheduledRoutineNowOutput`].

use orch_domain::AutomationRun;

/// Result of a manual scheduled routine invocation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RunScheduledRoutineNowOutput {
    /// Persisted run history row.
    pub run: AutomationRun,
}
