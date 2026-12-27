//! Request body for permission evaluation.

use serde::{Deserialize, Serialize};
use specta::Type;

/// Evaluates whether an agent action may proceed autonomously.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct EvaluateInteractivePermissionBody {
    /// Optional project id.
    pub project_id: Option<String>,
    /// Agent profile slug.
    pub agent_profile_slug: String,
    /// Workflow stage token.
    pub stage: String,
    /// Action kind token.
    pub action_kind: String,
    /// Target label.
    pub target: String,
    /// Optional command detail.
    pub command_or_detail: Option<String>,
    /// Risk rationale for the UI.
    pub risk_rationale: String,
}
