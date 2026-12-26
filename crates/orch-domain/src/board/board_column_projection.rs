//! Pure rules deriving [`super::board_column::BoardColumn`] from card state.

use super::board_column::BoardColumn;
use super::card::Card;
use super::card_journey_step::CardJourneyStep;
use super::card_phase::CardPhase;
use super::card_status::CardStatus;
use super::needs_you_reason::NeedsYouReason;

/// Signals that force **Needs you** projection.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct NeedsYouSignals {
    /// Pending flow or permission approvals on the card.
    pub pending_approval_count: u32,
    /// Count of `[NEEDS CLARIFICATION]` markers in `spec.md`.
    pub unresolved_clarification_count: u32,
    /// Linked agent session is stalled.
    pub session_stalled: bool,
    /// Reconciliation recommends awaiting a human gate.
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

/// Derives the Kanban column from live card state and orchestration signals.
#[must_use]
pub fn project_board_column(
    card: &Card,
    agent_run_active: bool,
    signals: NeedsYouSignals,
) -> BoardColumnProjection {
    if let Some(reason) = resolve_needs_you(card, signals) {
        return BoardColumnProjection {
            column: BoardColumn::NeedsYou,
            needs_you_reason: Some(reason),
        };
    }
    if agent_run_active {
        return BoardColumnProjection { column: BoardColumn::AgentWorking, needs_you_reason: None };
    }
    if card.status() == CardStatus::Done {
        return BoardColumnProjection { column: BoardColumn::Delivered, needs_you_reason: None };
    }
    let journey_step = CardJourneyStep::from_card_phase(card.phase());
    if journey_step == CardJourneyStep::Release
        || card.status() == CardStatus::Staging
        || matches!(card.phase(), CardPhase::Homolog | CardPhase::Production)
    {
        return BoardColumnProjection {
            column: BoardColumn::InHomologation,
            needs_you_reason: None,
        };
    }
    if card.status() == CardStatus::WithAgent {
        return BoardColumnProjection { column: BoardColumn::AgentWorking, needs_you_reason: None };
    }
    BoardColumnProjection { column: BoardColumn::ReadyToContinue, needs_you_reason: None }
}

fn resolve_needs_you(card: &Card, signals: NeedsYouSignals) -> Option<NeedsYouReason> {
    if signals.pending_approval_count > 0 {
        return Some(NeedsYouReason::PendingApproval);
    }
    if signals.unresolved_clarification_count > 0 {
        return Some(NeedsYouReason::UnresolvedClarification);
    }
    if signals.session_stalled {
        return Some(NeedsYouReason::StalledSession);
    }
    if signals.awaiting_human_gate {
        return Some(NeedsYouReason::HumanGate);
    }
    if card.status() == CardStatus::WithYou {
        return Some(NeedsYouReason::StatusWithYou);
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::board::{Card, CardId, CardSize, CardStatus, CardType, CreateCardParams};

    fn sample_card() -> Card {
        Card::create(CreateCardParams {
            id: CardId::new("c1").expect("id"),
            title: "T".to_owned(),
            description: None,
            card_type: CardType::Feature,
            card_size: CardSize::Medium,
            sprint_id: None,
            owner_handle: None,
        })
        .expect("card")
    }

    #[test]
    fn pending_approval_forces_needs_you() {
        let card = sample_card();
        let out = project_board_column(
            &card,
            false,
            NeedsYouSignals { pending_approval_count: 1, ..Default::default() },
        );
        assert_eq!(out.column, BoardColumn::NeedsYou);
        assert_eq!(out.needs_you_reason, Some(NeedsYouReason::PendingApproval));
    }

    #[test]
    fn active_run_projects_agent_working() {
        let card = sample_card();
        let out = project_board_column(&card, true, NeedsYouSignals::default());
        assert_eq!(out.column, BoardColumn::AgentWorking);
    }

    #[test]
    fn done_projects_delivered() {
        let mut card = sample_card();
        card.transition_to(CardStatus::WithAgent).expect("agent");
        card.transition_to(CardStatus::Done).expect("done");
        let out = project_board_column(&card, false, NeedsYouSignals::default());
        assert_eq!(out.column, BoardColumn::Delivered);
    }
}
