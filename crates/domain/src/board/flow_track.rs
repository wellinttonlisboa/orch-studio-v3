//! [`FlowTrack`] — the stages a card goes through.

use super::card_size::CardSize;
use super::card_stage::CardStage;
use super::card_type::CardType;
use super::track_definition::TrackDefinition;

/// Stages for a `(CardType, CardSize)` pair.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FlowTrack {
    definition: TrackDefinition,
}

impl FlowTrack {
    /// Resolves the flow track for type and size.
    #[must_use]
    pub const fn resolve(card_type: CardType, card_size: CardSize) -> Self {
        Self { definition: TrackDefinition::for_card(card_type, card_size) }
    }

    /// Underlying static track definition.
    #[must_use]
    pub const fn definition(self) -> TrackDefinition {
        self.definition
    }

    /// Whether a card of this track goes through `stage`.
    #[must_use]
    pub fn is_stage_active(self, stage: CardStage) -> bool {
        !self.definition.skipped_stages().contains(&stage)
    }

    /// Stages with work to do, in order.
    #[must_use]
    pub fn active_stages(self) -> Vec<CardStage> {
        CardStage::WORK.into_iter().filter(|stage| self.is_stage_active(*stage)).collect()
    }

    /// Stages this track leaves out, in order.
    #[must_use]
    pub fn skipped_stages(self) -> Vec<CardStage> {
        CardStage::WORK.into_iter().filter(|stage| !self.is_stage_active(*stage)).collect()
    }

    /// Stage that comes after `current`, which may itself be a skipped one; `None` once done.
    #[must_use]
    pub fn next_stage(self, current: CardStage) -> Option<CardStage> {
        CardStage::WORK
            .into_iter()
            .chain([CardStage::Done])
            .find(|stage| *stage > current && self.is_stage_active(*stage))
    }

    /// Extra spec artifacts required for this track (e.g. hotfix postmortem).
    #[must_use]
    pub fn extra_spec_artifacts(self) -> &'static [&'static str] {
        if self.definition.card_type() == CardType::Hotfix { &["postmortem.md"] } else { &[] }
    }
}
