//! [`TasksMdSummary`] — aggregate completion counts.

use super::tasks_md_task_item::TasksMdTaskItem;

/// Parsed `tasks.md` checklist with counts.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TasksMdSummary {
    /// Parsed task rows.
    pub tasks: Vec<TasksMdTaskItem>,
    /// Total checklist items.
    pub total: u32,
    /// Completed checklist items.
    pub completed: u32,
}

impl TasksMdSummary {
    /// Builds summary from parsed tasks.
    #[must_use]
    pub fn from_tasks(tasks: Vec<TasksMdTaskItem>) -> Self {
        let total = tasks.len() as u32;
        let completed = tasks.iter().filter(|t| t.checked).count() as u32;
        Self { tasks, total, completed }
    }
}
