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
}

/// Result of projecting a card onto the five-column board.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BoardColumnProjection {
    /// Derived column.
    pub column: BoardColumn,
    /// When projected into **Needs you**, the primary reason.
    pub needs_you_reason: Option<NeedsYouReason>,
}

/// Derives the board column. A delivered card waits for nothing, and while an agent works there is
/// nothing to decide yet, unless the agent itself asks.
#[must_use]
pub fn project_board_column(stage: CardStage, signals: CardSignals) -> BoardColumnProjection {
    let at = |column| BoardColumnProjection { column, needs_you_reason: None };
    if stage == CardStage::Done {
        return at(BoardColumn::Delivered);
    }
    if signals.agent_running && !signals.agent_waits {
        return at(BoardColumn::AgentWorking);
    }
    if let Some(reason) = needs_you(signals) {
        return BoardColumnProjection {
            column: BoardColumn::NeedsYou,
            needs_you_reason: Some(reason),
        };
    }
    at(if stage == CardStage::Release {
        BoardColumn::InHomologation
    } else {
        BoardColumn::ReadyToContinue
    })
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
    fn the_stage_decides_when_nothing_happens() {
        let quiet = CardSignals::default();
        assert_eq!(column(CardStage::Specify, quiet), BoardColumn::ReadyToContinue);
        assert_eq!(column(CardStage::Verdict, quiet), BoardColumn::ReadyToContinue);
        assert_eq!(column(CardStage::Release, quiet), BoardColumn::InHomologation);
        assert_eq!(column(CardStage::Done, quiet), BoardColumn::Delivered);
    }

    #[test]
    fn a_working_agent_comes_before_decisions_and_neither_reaches_a_delivered_card() {
        let busy = CardSignals {
            agent_running: true,
            awaiting_human_gate: true,
            ..CardSignals::default()
        };
        assert_eq!(column(CardStage::Implement, busy), BoardColumn::AgentWorking);
        assert_eq!(column(CardStage::Done, busy), BoardColumn::Delivered);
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
}
