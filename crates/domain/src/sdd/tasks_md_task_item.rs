//! One checklist row parsed from `tasks.md`.

/// Structured task line from a markdown checkbox list.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TasksMdTaskItem {
    /// Zero-based line index in the source file.
    pub line_index: u32,
    /// Optional `## Phase` heading group name.
    pub phase: Option<String>,
    /// Checkbox state.
    pub checked: bool,
    /// Visible task label after the checkbox marker.
    pub label: String,
}
