//! Output after toggling a task checkbox.

use orch_domain::TasksMdSummary;

/// Updated tasks.md summary.
pub struct ToggleCardSpecTaskOutput {
    /// New file body.
    pub content: String,
    /// Parsed summary after toggle.
    pub summary: TasksMdSummary,
}
