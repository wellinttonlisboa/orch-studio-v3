//! Pure two-layer permission evaluator.

use crate::PermissionCeiling;

use super::interactive_approval_id::InteractiveApprovalId;
use super::interactive_approval_request::InteractiveApprovalRequest;
use super::permission_mode::PermissionMode;
use super::requested_action::RequestedAction;
use crate::agent_profile::StageBinding;
use crate::{AgentProfileSlug, ProjectId};

/// Outcome of permission evaluation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PermissionEvaluation {
    /// Action may proceed autonomously.
    Allowed,
    /// Human must approve via interactive gate first.
    ApprovalRequired(Box<InteractiveApprovalRequest>),
}

/// Evaluates layer-1 ceiling and layer-2 interactive gate for an action.
#[must_use]
pub fn evaluate_permission(
    permission_ceiling: PermissionCeiling,
    project_id: Option<ProjectId>,
    agent_profile_slug: AgentProfileSlug,
    stage: StageBinding,
    action: &RequestedAction,
    approval_id: InteractiveApprovalId,
    now_unix_ms: i64,
) -> PermissionEvaluation {
    let ceiling_mode = PermissionMode::from_permission_ceiling(permission_ceiling);
    let required = action.kind().required_autonomous_mode();

    let autonomous_ok = ceiling_mode >= required && !action.kind().always_interactive();
    if autonomous_ok {
        return PermissionEvaluation::Allowed;
    }

    let request = InteractiveApprovalRequest::new_pending(
        approval_id,
        project_id,
        agent_profile_slug,
        stage,
        action,
        ceiling_mode,
        now_unix_ms,
    );
    PermissionEvaluation::ApprovalRequired(Box::new(request))
}

#[cfg(test)]
#[allow(clippy::unreachable)]
mod tests {
    use super::*;
    use crate::RequestedActionKind;
    use crate::agent_profile::StageBinding;

    fn sample_action(kind: RequestedActionKind) -> RequestedAction {
        RequestedAction::new(kind, "/tmp/demo", None, "test rationale")
    }

    #[test]
    fn refiner_file_write_requires_approval() {
        let slug = AgentProfileSlug::new("refiner").expect("slug");
        let id = InteractiveApprovalId::new("apr-1").expect("id");
        let action = sample_action(RequestedActionKind::FileWrite);
        let result = evaluate_permission(
            PermissionCeiling::ReadOnly,
            None,
            slug,
            StageBinding::Specify,
            &action,
            id,
            1,
        );
        let PermissionEvaluation::ApprovalRequired(req) = result else {
            unreachable!("expected ApprovalRequired");
        };
        assert_eq!(req.action_kind(), RequestedActionKind::FileWrite);
        assert_eq!(req.agent_profile_slug().as_str(), "refiner");
    }

    #[test]
    fn implementer_file_write_allowed() {
        let slug = AgentProfileSlug::new("implementer").expect("slug");
        let id = InteractiveApprovalId::new("apr-2").expect("id");
        let action = sample_action(RequestedActionKind::FileWrite);
        let result = evaluate_permission(
            PermissionCeiling::WorkspaceWrite,
            None,
            slug,
            StageBinding::Implement,
            &action,
            id,
            1,
        );
        assert_eq!(result, PermissionEvaluation::Allowed);
    }

    #[test]
    fn merge_always_interactive_even_for_workspace_write() {
        let slug = AgentProfileSlug::new("implementer").expect("slug");
        let id = InteractiveApprovalId::new("apr-3").expect("id");
        let action = sample_action(RequestedActionKind::MergePr);
        let result = evaluate_permission(
            PermissionCeiling::WorkspaceWrite,
            None,
            slug,
            StageBinding::Implement,
            &action,
            id,
            1,
        );
        assert!(matches!(result, PermissionEvaluation::ApprovalRequired(_)));
    }
}
