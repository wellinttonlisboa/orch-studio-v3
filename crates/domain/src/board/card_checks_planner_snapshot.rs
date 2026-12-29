//! [`CardChecksPlannerSnapshot`].

use crate::sdd::{SpecCheck, SpecChecks, TasksMdSummary};

/// What the planner looks at in the checks of a card.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct CardChecksPlannerSnapshot {
    checklist: bool,
    analyzed: bool,
    compared: bool,
    may_compare: bool,
    tasks_left: bool,
    tasks_done: bool,
}

impl CardChecksPlannerSnapshot {
    /// From the checks of a card, whether it has a checklist, and its tasks.
    #[must_use]
    pub fn new(checks: &SpecChecks, has_checklist: bool, tasks: &TasksMdSummary) -> Self {
        Self {
            checklist: has_checklist,
            analyzed: checks.is_analyzed(),
            compared: checks.is_compared(),
            may_compare: checks.can_compare_again(),
            tasks_left: tasks.completed < tasks.total,
            tasks_done: tasks.total > 0 && tasks.completed == tasks.total,
        }
    }

    /// Whether a check still has something to say.
    #[must_use]
    pub const fn misses(self, check: SpecCheck) -> bool {
        match check {
            SpecCheck::Checklist => !self.checklist,
            SpecCheck::Analyze => !self.analyzed,
            SpecCheck::Converge => !self.compared && self.may_compare,
        }
    }

    /// Whether the code was compared and something was missing, that nobody did yet.
    #[must_use]
    pub const fn found_work(self) -> bool {
        self.compared && self.tasks_left
    }

    /// Whether every task is done.
    #[must_use]
    pub const fn tasks_done(self) -> bool {
        self.tasks_done
    }
}
