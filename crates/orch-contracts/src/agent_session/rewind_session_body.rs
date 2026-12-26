//! Execute rewind body.

use serde::{Deserialize, Serialize};
use specta::Type;

/// Rewind execution payload.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct RewindSessionBody {
    /// `conversation_only` or `conversation_and_files`.
    pub mode: String,
}
