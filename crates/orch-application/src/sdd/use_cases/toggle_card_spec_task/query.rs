//! Command to toggle one `tasks.md` checkbox.

/// Toggles a task row by source line index.
pub struct ToggleCardSpecTaskQuery {
    /// Project id.
    pub project_id: String,
    /// Card id.
    pub card_id: String,
    /// Zero-based line index in `tasks.md`.
    pub line_index: u32,
}
