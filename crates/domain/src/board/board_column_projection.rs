//! Pure rules deriving [`super::board_column::BoardColumn`] from card state.

use super::board_column::BoardColumn;
use super::card_stage::CardStage;
use super::needs_you_reason::NeedsYouReason;

/// What happens around a card right now.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct CardSignals {
    /// An agent is working on the card.
    pub agent_running: bool,
    /// It stands still until a person answers.
    pub agent_waits: bool,
    /// Pending flow approvals on the card.
    pub pending_approval_count: u32,
    /// Blocking questions without an answer.
    pub open_question_count: u32,
    /// Count of `[NEEDS CLARIFICATION]` markers in `spec.md`.
    pub unresolved_clarification_count: u32,
    /// The last run of the current stage failed.
    pub last_run_failed: bool,
    /// The next step is a decision of a person.
    pub awaiting_human_gate: bool,
    /// A build, deployment, or retry is running.
    pub deployment_running: bool,
    /// Checks, a queue, or another wake still holds the card.
    pub checks_pending: bool,
    /// The card has its own open pull request.
    pub open_pull_request: bool,
    /// Homolog or Production is still unfinished.
    pub release_pending: bool,
    /// A pull request merge is in flight and does not finish the workflow.
    pub merging_pull_request: bool,
}

/// Result of projecting a card onto the five-column board.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BoardColumnProjection {
    /// Derived column.
    pub column: BoardColumn,
    /// When projected into **Needs you**, the primary reason.
    pub needs_you_reason: Option<NeedsYouReason>,
}

/// Derives the board column.
///
/// Needs you wins over running work and over an open pull request.
/// A merged pull request does not finish a card while Homolog or Production is still pending.
/// An idle card that has not finished stays in Waiting.
#[must_use]
pub fn project_board_column(stage: CardStage, signals: CardSignals) -> BoardColumnProjection {
    let at = |column| BoardColumnProjection { column, needs_you_reason: None };
    if let Some(reason) = needs_you(signals) {
        return BoardColumnProjection {
            column: BoardColumn::NeedsYou,
            needs_you_reason: Some(reason),
        };
    }
    if signals.agent_running || signals.deployment_running {
        return at(BoardColumn::Working);
    }
    if workflow_complete(stage, signals) {
        return at(BoardColumn::Done);
    }
    if waiting(signals) {
        return at(BoardColumn::Waiting);
    }
    if signals.open_pull_request {
        return at(BoardColumn::InReview);
    }
    at(BoardColumn::Waiting)
}

fn workflow_complete(stage: CardStage, signals: CardSignals) -> bool {
    stage == CardStage::Done && !signals.release_pending && !signals.merging_pull_request
}

fn waiting(signals: CardSignals) -> bool {
    signals.checks_pending
        || signals.release_pending
        || signals.merging_pull_request
        || !signals.open_pull_request
}

fn needs_you(signals: CardSignals) -> Option<NeedsYouReason> {
    [
        (signals.agent_waits, NeedsYouReason::AgentRequest),
        (signals.pending_approval_count > 0, NeedsYouReason::PendingApproval),
        (signals.open_question_count > 0, NeedsYouReason::OpenQuestion),
        (signals.unresolved_clarification_count > 0, NeedsYouReason::UnresolvedClarification),
        (signals.last_run_failed, NeedsYouReason::FailedRun),
        (signals.awaiting_human_gate, NeedsYouReason::HumanGate),
    ]
    .into_iter()
    .find_map(|(waits, reason)| waits.then_some(reason))
}

#[cfg(test)]
mod tests {
    use super::{CardSignals, project_board_column};
    use crate::board::{BoardColumn, CardStage, NeedsYouReason};

    fn column(stage: CardStage, signals: CardSignals) -> BoardColumn {
        project_board_column(stage, signals).column
    }

    #[test]
    fn idle_unfinished_cards_wait_and_are_never_done() {
        let quiet = CardSignals::default();
        assert_eq!(column(CardStage::Specify, quiet), BoardColumn::Waiting);
        assert_eq!(column(CardStage::Plan, quiet), BoardColumn::Waiting);
        assert_eq!(column(CardStage::Tasks, quiet), BoardColumn::Waiting);
        assert_eq!(column(CardStage::Implement, quiet), BoardColumn::Waiting);
        assert_eq!(column(CardStage::Review, quiet), BoardColumn::Waiting);
        assert_eq!(column(CardStage::Release, quiet), BoardColumn::Waiting);
    }

    #[test]
    fn a_delivered_card_is_done_only_when_the_workflow_finished() {
        assert_eq!(column(CardStage::Done, CardSignals::default()), BoardColumn::Done);
        let pending = CardSignals { release_pending: true, ..CardSignals::default() };
        assert_eq!(column(CardStage::Done, pending), BoardColumn::Waiting);
        let merging = CardSignals { merging_pull_request: true, ..CardSignals::default() };
        assert_eq!(column(CardStage::Release, merging), BoardColumn::Waiting);
        assert_ne!(column(CardStage::Release, merging), BoardColumn::Done);
    }

    #[test]
    fn needs_you_wins_over_running_work_and_over_an_open_pull_request() {
        let busy = CardSignals {
            agent_running: true,
            awaiting_human_gate: true,
            open_pull_request: true,
            ..CardSignals::default()
        };
        let shown = project_board_column(CardStage::Implement, busy);
        assert_eq!(shown.column, BoardColumn::NeedsYou);
        assert_eq!(shown.needs_you_reason, Some(NeedsYouReason::HumanGate));
    }

    #[test]
    fn a_working_agent_is_working_when_nobody_has_to_act() {
        let busy = CardSignals { agent_running: true, ..CardSignals::default() };
        assert_eq!(column(CardStage::Implement, busy), BoardColumn::Working);
        let deploy = CardSignals { deployment_running: true, ..CardSignals::default() };
        assert_eq!(column(CardStage::Release, deploy), BoardColumn::Working);
    }

    #[test]
    fn an_agent_that_asks_needs_the_person_now() {
        let asks = CardSignals {
            agent_running: true,
            agent_waits: true,
            open_question_count: 1,
            ..CardSignals::default()
        };
        let shown = project_board_column(CardStage::Implement, asks);
        assert_eq!(shown.column, BoardColumn::NeedsYou);
        assert_eq!(shown.needs_you_reason, Some(NeedsYouReason::AgentRequest));
    }

    #[test]
    fn waiting_takes_precedence_over_an_open_pull_request() {
        let checks =
            CardSignals { open_pull_request: true, checks_pending: true, ..CardSignals::default() };
        assert_eq!(column(CardStage::Review, checks), BoardColumn::Waiting);
        let release = CardSignals {
            open_pull_request: true,
            release_pending: true,
            ..CardSignals::default()
        };
        assert_eq!(column(CardStage::Release, release), BoardColumn::Waiting);
    }

    #[test]
    fn a_settled_card_with_its_own_open_pull_request_is_in_review() {
        let review = CardSignals { open_pull_request: true, ..CardSignals::default() };
        assert_eq!(column(CardStage::Review, review), BoardColumn::InReview);
    }

    #[test]
    fn the_most_pressing_reason_is_the_one_shown() {
        let signals = CardSignals {
            open_question_count: 1,
            last_run_failed: true,
            awaiting_human_gate: true,
            ..CardSignals::default()
        };
        let shown = project_board_column(CardStage::Release, signals);
        assert_eq!(shown.column, BoardColumn::NeedsYou);
        assert_eq!(shown.needs_you_reason, Some(NeedsYouReason::OpenQuestion));
    }

    #[test]
    fn columns_stay_in_compozy_order() {
        assert_eq!(
            BoardColumn::all_ordered().iter().map(|column| column.as_str()).collect::<Vec<_>>(),
            ["needs_you", "working", "waiting", "in_review", "done"]
        );
    }
}
