//! Evaluate interactive permission use case.

use crate::agent_profile::ports::AgentProfileRepository;
use crate::permissions::ports::{InteractiveApprovalRepository, SessionPermissionGrantStore};
use crate::shared::ports::{Clock, PortError, domain_unix_ms};
use orch_domain::{
    AgentProfileSlug, CardStage, InteractiveApprovalId, InteractiveApprovalRequest,
    PermissionEvaluation, ProjectId, RequestedAction, evaluate_permission,
};

/// Input for autonomous permission evaluation / approval creation.
pub struct EvaluateInteractivePermissionQuery {
    /// Optional active project.
    pub project_id: Option<ProjectId>,
    /// Agent profile initiating the action.
    pub agent_profile_slug: AgentProfileSlug,
    /// Workflow stage.
    pub stage: CardStage,
    /// Requested operation.
    pub action: RequestedAction,
}

/// Result of permission evaluation.
pub struct EvaluateInteractivePermissionOutput {
    /// Evaluation outcome.
    pub evaluation: PermissionEvaluation,
    /// Persisted approval when evaluation requires human gate.
    pub saved_approval: Option<InteractiveApprovalRequest>,
}

/// Evaluates two-layer permissions and persists interactive approvals when required.
pub struct EvaluateInteractivePermissionHandler<'a> {
    profiles: &'a dyn AgentProfileRepository,
    approvals: &'a dyn InteractiveApprovalRepository,
    session_grants: &'a dyn SessionPermissionGrantStore,
    clock: &'a dyn Clock,
}

impl<'a> EvaluateInteractivePermissionHandler<'a> {
    /// Creates the handler.
    pub const fn new(
        profiles: &'a dyn AgentProfileRepository,
        approvals: &'a dyn InteractiveApprovalRepository,
        session_grants: &'a dyn SessionPermissionGrantStore,
        clock: &'a dyn Clock,
    ) -> Self {
        Self { profiles, approvals, session_grants, clock }
    }

    /// Executes evaluation.
    pub async fn handle(
        &self,
        query: EvaluateInteractivePermissionQuery,
    ) -> Result<EvaluateInteractivePermissionOutput, PortError> {
        let profile =
            self.profiles.find_by_slug(&query.agent_profile_slug).await?.ok_or_else(|| {
                PortError::Validation(format!(
                    "unknown agent profile: {}",
                    query.agent_profile_slug.as_str()
                ))
            })?;

        if self
            .session_grants
            .has_grant(query.project_id.as_ref(), &query.agent_profile_slug, query.action.kind())
            .await?
        {
            return Ok(EvaluateInteractivePermissionOutput {
                evaluation: PermissionEvaluation::Allowed,
                saved_approval: None,
            });
        }

        let now = domain_unix_ms(self.clock)?;
        let suffix: u128 = rand::random();
        let approval_id = InteractiveApprovalId::new(format!(
            "iap-{now}-{}-{suffix:032x}",
            query.action.kind().as_str()
        ))
        .map_err(|e| PortError::Validation(e.to_string()))?;

        let evaluation = evaluate_permission(
            profile.permission_ceiling(),
            query.project_id.clone(),
            query.agent_profile_slug.clone(),
            query.stage,
            &query.action,
            approval_id,
            now,
        );

        let (evaluation, saved_approval) = match evaluation {
            PermissionEvaluation::Allowed => (evaluation, None),
            PermissionEvaluation::ApprovalRequired(request) => {
                self.approvals.save(request.as_ref()).await?;
                let snapshot = Some(request.as_ref().clone());
                (PermissionEvaluation::ApprovalRequired(request), snapshot)
            }
        };

        Ok(EvaluateInteractivePermissionOutput { evaluation, saved_approval })
    }
}
