//! Closing DTO.

use serde::{Deserialize, Serialize};
use specta::Type;

/// Whether the app waits for its agents to end before it closes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct ClosingDto {
    /// Nothing new begins while it is near.
    pub near: bool,
}
