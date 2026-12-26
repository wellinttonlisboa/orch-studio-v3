//! [`SprintReport`] value object.

use std::collections::BTreeMap;

/// Aggregated card stage counts for a sprint's linked board cards.
#[derive(Debug, Clone, PartialEq)]
pub struct SprintReport {
    sprint_id: super::SprintId,
    total_linked_cards: u32,
    cards_by_stage: BTreeMap<&'static str, u32>,
    done_count: u32,
    completion_ratio: f64,
}

impl SprintReport {
    /// Builds a report from per-stage counts.
    pub fn from_counts(
        sprint_id: super::SprintId,
        cards_by_stage: BTreeMap<&'static str, u32>,
    ) -> Self {
        let total_linked_cards = cards_by_stage.values().copied().sum();
        let done_count = cards_by_stage.get("done").copied().unwrap_or(0);
        let completion_ratio = if total_linked_cards == 0 {
            0.0
        } else {
            f64::from(done_count) / f64::from(total_linked_cards)
        };
        Self { sprint_id, total_linked_cards, cards_by_stage, done_count, completion_ratio }
    }

    /// Sprint the report describes.
    #[must_use]
    pub fn sprint_id(&self) -> &super::SprintId {
        &self.sprint_id
    }

    /// Number of linked cards found on boards.
    #[must_use]
    pub const fn total_linked_cards(&self) -> u32 {
        self.total_linked_cards
    }

    /// Counts keyed by card stage token.
    #[must_use]
    pub fn cards_by_stage(&self) -> &BTreeMap<&'static str, u32> {
        &self.cards_by_stage
    }

    /// Cards delivered.
    #[must_use]
    pub const fn done_count(&self) -> u32 {
        self.done_count
    }

    /// Ratio of done cards to total linked (0.0–1.0).
    #[must_use]
    pub fn completion_ratio(&self) -> f64 {
        self.completion_ratio
    }
}
