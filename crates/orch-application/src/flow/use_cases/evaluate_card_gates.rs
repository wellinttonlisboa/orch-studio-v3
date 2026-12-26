//! Evaluate card gates use case.

use crate::agent::ports::CanonicalRulesLoader;
use crate::board::ports::BoardRepository;
use crate::flow::ports::{AgentQuestionRepository, ApprovalRepository};
use crate::project::ports::ProjectRepository;
use crate::shared::ports::PortError;
use crate::worktree::ports::{CardWorktreeGit, WorktreeMetadataRepository};
use orch_domain::{
    CardGateContext, CardId, FlowGate, GateEvaluation, ProjectId, evaluate_flow_gates,
};
use std::path::Path;

/// Evaluates guardrails for a card gate.
pub struct EvaluateCardGatesQuery {
    /// Registered project id.
    pub project_id: String,
    /// Card undergoing the gate check.
    pub card_id: String,
    /// Flow gate token to evaluate.
    pub gate: String,
}

/// Gate evaluation result.
pub struct EvaluateCardGatesOutput {
    /// Domain gate evaluation aggregate.
    pub evaluation: GateEvaluation,
}

/// Runs guardrail checks for a card gate.
pub struct EvaluateCardGatesHandler<'a> {
    projects: &'a dyn ProjectRepository,
    boards: &'a dyn BoardRepository,
    approvals: &'a dyn ApprovalRepository,
    questions: &'a dyn AgentQuestionRepository,
    worktrees: &'a dyn WorktreeMetadataRepository,
    worktree_git: &'a dyn CardWorktreeGit,
    rules_loader: &'a dyn CanonicalRulesLoader,
}

impl<'a> EvaluateCardGatesHandler<'a> {
    /// Creates the handler.
    #[must_use]
    pub const fn new(
        projects: &'a dyn ProjectRepository,
        boards: &'a dyn BoardRepository,
        approvals: &'a dyn ApprovalRepository,
        questions: &'a dyn AgentQuestionRepository,
        worktrees: &'a dyn WorktreeMetadataRepository,
        worktree_git: &'a dyn CardWorktreeGit,
        rules_loader: &'a dyn CanonicalRulesLoader,
    ) -> Self {
        Self { projects, boards, approvals, questions, worktrees, worktree_git, rules_loader }
    }

    /// Evaluates domain guardrails for the requested gate.
    pub async fn handle(
        &self,
        query: EvaluateCardGatesQuery,
    ) -> Result<EvaluateCardGatesOutput, PortError> {
        let project_id =
            ProjectId::new(query.project_id).map_err(|e| PortError::Validation(e.to_string()))?;
        let card_id =
            CardId::new(query.card_id).map_err(|e| PortError::Validation(e.to_string()))?;
        let gate = FlowGate::from_str_token(&query.gate)
            .map_err(|e| PortError::Validation(e.to_string()))?;
        let board = self.boards.load(&project_id).await?;
        let card = board
            .card(&card_id)
            .ok_or_else(|| PortError::Validation("card not found".to_owned()))?;

        let approvals = self.approvals.list(&project_id).await?;
        let questions = self.questions.list(&project_id).await?;

        let worktree_dirty = self.worktree_dirty(&project_id, &card_id).await?;

        // A project without rules is only worth a warning.
        let rules_lint_ok = match self.rules_loader.load(&project_id).await {
            Ok(rules) => !rules.body().trim().is_empty(),
            Err(PortError::NotFound(_)) => false,
            Err(error) => return Err(error),
        };

        let context =
            CardGateContext::new(card, &questions, &approvals, worktree_dirty, rules_lint_ok);
        let evaluation = evaluate_flow_gates(gate, card_id, context);
        Ok(EvaluateCardGatesOutput { evaluation })
    }

    async fn worktree_dirty(
        &self,
        project_id: &ProjectId,
        card_id: &CardId,
    ) -> Result<Option<bool>, PortError> {
        let Some(record) = self.worktrees.find_by_card(project_id, card_id).await? else {
            return Ok(None);
        };
        let project = self
            .projects
            .find_by_id(project_id)
            .await?
            .ok_or_else(|| PortError::Validation("project not found".into()))?;
        let worktree_dir = Path::new(project.path().as_str()).join(record.path());
        let dirty = self
            .worktree_git
            .is_dirty(worktree_dir.to_string_lossy().as_ref())
            .await
            .unwrap_or(true);
        Ok(Some(dirty))
    }
}
