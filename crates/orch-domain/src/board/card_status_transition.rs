//! Allowed single-step [`CardStatus`] moves for live workflow changes.

use super::card_status::CardStatus;

const ALLOWED: [(CardStatus, CardStatus); 16] = [
    (CardStatus::Waiting, CardStatus::WithAgent),
    (CardStatus::Waiting, CardStatus::WithYou),
    (CardStatus::WithAgent, CardStatus::Waiting),
    (CardStatus::WithAgent, CardStatus::WithYou),
    (CardStatus::WithAgent, CardStatus::Staging),
    (CardStatus::WithAgent, CardStatus::Done),
    (CardStatus::WithYou, CardStatus::Waiting),
    (CardStatus::WithYou, CardStatus::WithAgent),
    (CardStatus::WithYou, CardStatus::Staging),
    (CardStatus::Staging, CardStatus::WithAgent),
    (CardStatus::Staging, CardStatus::WithYou),
    (CardStatus::Staging, CardStatus::Done),
    (CardStatus::Done, CardStatus::Staging),
    (CardStatus::Done, CardStatus::WithAgent),
    (CardStatus::Waiting, CardStatus::Staging),
    (CardStatus::WithYou, CardStatus::Done),
];

/// Returns whether `to` is reachable from `from` in one move.
#[must_use]
pub fn allows_card_status_transition(from: CardStatus, to: CardStatus) -> bool {
    if from == to {
        return true;
    }
    ALLOWED.iter().any(|(a, b)| *a == from && *b == to)
}

#[cfg(test)]
mod tests {
    use super::CardStatus::{Done, Staging, Waiting, WithAgent, WithYou};
    use super::allows_card_status_transition;

    #[test]
    fn waiting_to_agent_and_staging() {
        assert!(allows_card_status_transition(Waiting, WithAgent));
        assert!(allows_card_status_transition(Waiting, Staging));
        assert!(!allows_card_status_transition(Waiting, Done));
    }

    #[test]
    fn agent_can_finish_or_hand_off() {
        assert!(allows_card_status_transition(WithAgent, WithYou));
        assert!(allows_card_status_transition(WithAgent, Done));
        assert!(allows_card_status_transition(Done, WithAgent));
        assert!(allows_card_status_transition(WithYou, WithAgent));
    }
}
