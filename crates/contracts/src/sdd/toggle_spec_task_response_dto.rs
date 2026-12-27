//! Toggle task response.

use serde::{Deserialize, Serialize};
use specta::Type;

use super::tasks_md_summary_dto::TasksMdSummaryDto;

/// Updated `tasks.md` after toggle.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct ToggleSpecTaskResponseDto {
    /// File body.
    pub content: String,
    /// Summary counts.
    pub summary: TasksMdSummaryDto,
}
