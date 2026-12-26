//! Approvals and questions.

use super::OrchRuntime;
use super::foundation::Foundation;
use super::project::ProjectPorts;
use orch_application::flow::ports::{AgentQuestionRepository, ApprovalRepository};
use orch_application::permissions::ports::{
    InteractiveApprovalRepository, SessionPermissionGrantStore,
};
use orch_infrastructure::flow::{FileAgentQuestionRepository, FileApprovalRepository};
use orch_infrastructure::permissions::{
    InMemorySessionPermissionGrantStore, SqliteInteractiveApprovalRepository,
};
use std::sync::Arc;

/// Approvals and questions.
pub(super) struct FlowPorts {
    pub(super) approvals: Arc<dyn ApprovalRepository>,
    pub(super) agent_questions: Arc<dyn AgentQuestionRepository>,
    pub(super) interactive_approvals: Arc<dyn InteractiveApprovalRepository>,
    pub(super) session_permission_grants: Arc<dyn SessionPermissionGrantStore>,
}

impl FlowPorts {
    pub(super) fn wire(base: &Foundation, project: &ProjectPorts) -> Self {
        let approvals: Arc<dyn ApprovalRepository> =
            Arc::new(FileApprovalRepository::new(Arc::clone(&project.projects)));
        let agent_questions: Arc<dyn AgentQuestionRepository> =
            Arc::new(FileAgentQuestionRepository::new(Arc::clone(&project.projects)));
        let interactive_approvals: Arc<dyn InteractiveApprovalRepository> =
            Arc::new(SqliteInteractiveApprovalRepository::new(base.database.clone()));
        let session_permission_grants: Arc<dyn SessionPermissionGrantStore> =
            Arc::new(InMemorySessionPermissionGrantStore::new());
        Self { approvals, agent_questions, interactive_approvals, session_permission_grants }
    }
}

impl OrchRuntime {
    /// Approval requests repository.
    #[must_use]
    pub fn approvals(&self) -> &dyn ApprovalRepository {
        self.flow.approvals.as_ref()
    }

    /// Agent question repository.
    #[must_use]
    pub fn agent_questions(&self) -> &dyn AgentQuestionRepository {
        self.flow.agent_questions.as_ref()
    }

    /// Interactive permission approval repository (PR-02).
    #[must_use]
    pub fn interactive_approvals(&self) -> &dyn InteractiveApprovalRepository {
        self.flow.interactive_approvals.as_ref()
    }

    /// Session-scoped permission grants (PR-02).
    #[must_use]
    pub fn session_permission_grants(&self) -> &dyn SessionPermissionGrantStore {
        self.flow.session_permission_grants.as_ref()
    }
}
