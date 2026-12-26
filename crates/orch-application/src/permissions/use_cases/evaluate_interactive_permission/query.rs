//! [`EvaluateInteractivePermissionQuery`].

use orch_domain::StageBinding;
use orch_domain::{AgentProfileSlug, ProjectId, RequestedAction};

/// Input for autonomous permission evaluation / approval creation.
pub struct EvaluateInteractivePermissionQuery {
    /// Optional active project.
    pub project_id: Option<ProjectId>,
    /// Agent profile initiating the action.
    pub agent_profile_slug: AgentProfileSlug,
    /// Workflow stage.
    pub stage: StageBinding,
    /// Requested operation.
    pub action: RequestedAction,
}
