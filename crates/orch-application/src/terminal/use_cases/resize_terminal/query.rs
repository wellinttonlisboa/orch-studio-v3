//! Query input.

/// Resizes a PTY grid.
pub struct ResizeTerminalQuery {
    pub session_id: String,
    pub rows: u16,
    pub cols: u16,
}
