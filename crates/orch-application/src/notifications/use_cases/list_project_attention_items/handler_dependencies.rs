//! Dependencies for [`super::handler::ListProjectAttentionItemsHandler`].

use crate::board::ports::{AgentRunRegistry, BoardRepository, CardRolloutStore};
use crate::flow::ports::{AgentQuestionRepository, ApprovalRepository};
use crate::flow::use_cases::evaluate_card_gates::EvaluateCardGatesHandler;
use crate::notifications::ports::AttentionAcknowledgementRepository;
use crate::project::ports::ProjectRepository;
use crate::shared::ports::Clock;

/// Injected ports for project-scoped attention aggregation.
pub struct ListProjectAttentionItemsDependencies<'a> {
    /// Registered projects.
    pub projects: &'a dyn ProjectRepository,
    /// Board persistence.
    pub boards: &'a dyn BoardRepository,
    /// Rollout store.
    pub rollouts: &'a dyn CardRolloutStore,
    /// Agent run registry.
    pub runs: &'a dyn AgentRunRegistry,
    /// Approvals.
    pub approvals: &'a dyn ApprovalRepository,
    /// Blocking questions.
    pub questions: &'a dyn AgentQuestionRepository,
    /// Gate evaluator.
    pub gates: EvaluateCardGatesHandler<'a>,
    /// Acknowledgement store.
    pub acknowledgements: &'a dyn AttentionAcknowledgementRepository,
    /// Clock.
    pub clock: &'a dyn Clock,
}
