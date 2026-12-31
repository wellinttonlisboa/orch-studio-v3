//! Next short id of a board.

use super::card::Card;
use super::card_human_id::CardHumanId;
use super::error::BoardError;

/// Next unused sequence for `prefix` among the cards of a board.
pub fn next_card_human_id(prefix: &str, cards: &[Card]) -> Result<CardHumanId, BoardError> {
    let mut max = 0_u32;
    for card in cards {
        if let Some(id) = card.human_id()
            && id.as_str().starts_with(&format!("{prefix}-"))
        {
            max = max.max(id.number());
        }
    }
    CardHumanId::from_parts(prefix, max.saturating_add(1))
}

#[cfg(test)]
mod tests {
    use super::next_card_human_id;
    use crate::board::{Card, CardHumanId, CardId};

    #[test]
    fn starts_at_one_and_skips_taken_numbers() {
        let mut first = Card::new(CardId::new("card-1").expect("id"), "One").expect("card");
        first.set_human_id(CardHumanId::new("SP-1").expect("human"));
        let next = next_card_human_id("SP", &[first]).expect("next");
        assert_eq!(next.as_str(), "SP-2");
        let empty = next_card_human_id("SP", &[]).expect("first");
        assert_eq!(empty.as_str(), "SP-1");
    }
}
