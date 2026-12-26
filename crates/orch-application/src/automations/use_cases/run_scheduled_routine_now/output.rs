//! [`RunScheduledRoutineNowOutput`].

use orch_domain::AutomationRun;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RunScheduledRoutineNowOutput {
    pub run: AutomationRun,
}
