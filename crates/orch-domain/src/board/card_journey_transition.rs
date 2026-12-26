//! Allowed transitions between [`super::card_journey_step::CardJourneyStep`] values.

use super::card::Card;
use super::card_journey_step::CardJourneyStep;
use super::error::BoardError;

/// Advances or reopens a card's journey step (maps to pipeline phase).
pub fn transition_card_journey_step(
    card: &mut Card,
    target: CardJourneyStep,
    reopen: bool,
) -> Result<(), BoardError> {
    let current = CardJourneyStep::from_card_phase(card.phase());
    let ordering = CardJourneyStep::all_ordered();
    let current_idx = ordering.iter().position(|s| *s == current).ok_or(
        BoardError::InvalidCardJourneyTransition { from: current.as_str(), to: target.as_str() },
    )?;
    let target_idx = ordering.iter().position(|s| *s == target).ok_or(
        BoardError::InvalidCardJourneyTransition { from: current.as_str(), to: target.as_str() },
    )?;
    if reopen {
        if target_idx > current_idx {
            return Err(BoardError::InvalidCardJourneyTransition {
                from: current.as_str(),
                to: target.as_str(),
            });
        }
    } else if target_idx != current_idx + 1 && target != current {
        return Err(BoardError::InvalidCardJourneyTransition {
            from: current.as_str(),
            to: target.as_str(),
        });
    }
    let phase = if target == CardJourneyStep::Release && !reopen {
        // Land on homolog when entering release step.
        super::card_phase::CardPhase::Homolog
    } else {
        target.primary_phase()
    };
    card.set_phase(phase)
}
