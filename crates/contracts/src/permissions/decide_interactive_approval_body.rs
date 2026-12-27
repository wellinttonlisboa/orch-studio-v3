//! Decision body for interactive approvals.

use serde::{Deserialize, Serialize};
use specta::Type;

/// Human resolution for a pending interactive approval.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct DecideInteractiveApprovalBody {
    /// `approve_once`, `approve_for_session`, or `deny`.
    pub decision: String,
    /// Actor label.
    pub decided_by: String,
    /// Optional rationale.
    pub rationale: Option<String>,
}
