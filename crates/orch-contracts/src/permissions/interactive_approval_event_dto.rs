//! SSE payload for interactive approval changes.

use super::interactive_approval_dto::InteractiveApprovalDto;
use serde::{Deserialize, Serialize};
use specta::Type;

/// Pushed when an interactive approval is created or decided.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct InteractiveApprovalEventDto {
    /// `created` or `decided`.
    pub kind: String,
    /// Approval snapshot.
    pub approval: InteractiveApprovalDto,
}
