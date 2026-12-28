//! What the first screen is made of.

use application::overview::use_cases::WorkOverviewPorts;

use super::Runtime;

impl Runtime {
    /// The work of every project.
    #[must_use]
    pub fn work_overview(&self) -> WorkOverviewPorts<'_> {
        WorkOverviewPorts {
            projects: self.projects(),
            history: self.agent_run_history(),
            boards: self.boards(),
            rollouts: self.card_rollouts(),
            sessions: self.agent_sessions(),
            proposals: self.memory_proposals(),
            calendar: self.usage_report().calendar,
            clock: self.clock(),
        }
    }
}
