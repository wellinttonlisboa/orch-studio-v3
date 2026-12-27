//! Create checkpoint request body.

use serde::{Deserialize, Serialize};
use specta::Type;

/// Checkpoint creation payload.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct CreateSessionCheckpointBody {
    /// Optional label.
    pub label: Option<String>,
}
