//! Toggle `tasks.md` checkbox body.

use serde::{Deserialize, Serialize};
use specta::Type;

/// Checkbox toggle request.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct ToggleSpecTaskBody {
    /// Source line index.
    pub line_index: u32,
}
