//! Query input.

/// Writes PTY stdin bytes.
pub struct WriteTerminalInputQuery {
    pub session_id: String,
    pub data: Vec<u8>,
}
