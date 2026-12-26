//! Dependencies for [`super::handler::ListProjectAttentionItemsHandler`].

use crate::board::ports::{AgentRunRegistry, BoardRepository, CardRolloutStore};
use crate::board::situation::CardSituationReader;
use crate::flow::ports::{AgentQuestionRepository, ApprovalRepository};
use crate::notifications::ports::AttentionAcknowledgementRepository;
use crate::project::ports::ProjectRepository;
use crate::shared::ports::Clock;

/// Injected ports for project-scoped attention aggregation.
pub struct ListProjectAttentionItemsDependencies<'a> {
    /// Registered projects.
    pub projects: &'a dyn ProjectRepository,
    /// Board persistence.
    pub boards: &'a dyn BoardRepository,
    /// What is going on around the cards.
    pub situations: CardSituationReader<'a>,
    /// Rollout store.
    pub rollouts: &'a dyn CardRolloutStore,
    /// Agent run registry.
    pub runs: &'a dyn AgentRunRegistry,
    /// Approvals.
    pub approvals: &'a dyn ApprovalRepository,
    /// Blocking questions.
    pub questions: &'a dyn AgentQuestionRepository,
    /// Acknowledgement store.
    pub acknowledgements: &'a dyn AttentionAcknowledgementRepository,
    /// Clock.
    pub clock: &'a dyn Clock,
}
