//! Allowed single-step [`CardStatus`] moves for live workflow changes.

use super::card_status::CardStatus;

const ALLOWED: [(CardStatus, CardStatus); 14] = [
    (CardStatus::Backlog, CardStatus::InProgress),
    (CardStatus::Backlog, CardStatus::Blocked),
    (CardStatus::InProgress, CardStatus::Backlog),
    (CardStatus::InProgress, CardStatus::Staging),
    (CardStatus::InProgress, CardStatus::Blocked),
    (CardStatus::InProgress, CardStatus::Done),
    (CardStatus::Staging, CardStatus::InProgress),
    (CardStatus::Staging, CardStatus::Blocked),
    (CardStatus::Staging, CardStatus::Done),
    (CardStatus::Blocked, CardStatus::Backlog),
    (CardStatus::Blocked, CardStatus::InProgress),
    (CardStatus::Blocked, CardStatus::Staging),
    (CardStatus::Done, CardStatus::InProgress),
    (CardStatus::Done, CardStatus::Staging),
];

/// Returns whether a card may move from `from` to `to` in one step.
#[must_use]
pub fn allows_card_status_transition(from: CardStatus, to: CardStatus) -> bool {
    if from == to {
        return false;
    }
    ALLOWED.contains(&(from, to))
}

#[cfg(test)]
mod tests {
    use super::*;
    use CardStatus::{Backlog, Done, InProgress, Staging};

    #[test]
    fn allows_expected_forward_path() {
        assert!(allows_card_status_transition(Backlog, InProgress));
        assert!(allows_card_status_transition(InProgress, Staging));
        assert!(allows_card_status_transition(Staging, Done));
    }

    #[test]
    fn rejects_skipped_columns_and_identity() {
        assert!(!allows_card_status_transition(Backlog, Done));
        assert!(!allows_card_status_transition(Backlog, Staging));
        assert!(!allows_card_status_transition(Done, Done));
        assert!(!allows_card_status_transition(Done, Backlog));
    }
}
