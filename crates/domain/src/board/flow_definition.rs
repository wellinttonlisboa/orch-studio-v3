//! [`FlowDefinition`] — catalog entry for orchestration flow tracks.

use super::card_size::CardSize;
use super::card_type::CardType;
use super::flow_track::FlowTrack;

/// Resolves orchestration flow metadata for card type and size.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FlowDefinition;

impl FlowDefinition {
    /// Builds the executable flow track for a card.
    #[must_use]
    pub fn track_for(card_type: CardType, card_size: CardSize) -> FlowTrack {
        FlowTrack::resolve(card_type, card_size)
    }
}
