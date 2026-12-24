//! [`FlowTrack`] — active phase list and navigation for a card track.

use super::card_phase::CardPhase;
use super::card_size::CardSize;
use super::card_type::CardType;
use super::track_definition::TrackDefinition;

/// Runtime flow track for a `(CardType, CardSize)` pair.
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

    /// Whether `phase` runs on this track.
    #[must_use]
    pub fn is_phase_active(self, phase: CardPhase) -> bool {
        !self.definition.skipped_phases().contains(&phase)
    }

    /// Active phases in pipeline order.
    #[must_use]
    pub fn active_phases(self) -> Vec<CardPhase> {
        CardPhase::all_ordered()
            .iter()
            .copied()
            .filter(|phase| self.is_phase_active(*phase))
            .collect()
    }

    /// Skipped phases in pipeline order.
    #[must_use]
    pub fn skipped_phases(self) -> Vec<CardPhase> {
        CardPhase::all_ordered()
            .iter()
            .copied()
            .filter(|phase| !self.is_phase_active(*phase))
            .collect()
    }

    /// Next active phase after `current`, if any.
    #[must_use]
    pub fn next_active_phase(self, current: CardPhase) -> Option<CardPhase> {
        let active = self.active_phases();
        let idx = active.iter().position(|phase| *phase == current)?;
        active.get(idx + 1).copied()
    }

    /// Extra spec artifacts required for this track (e.g. hotfix postmortem).
    #[must_use]
    pub fn extra_spec_artifacts(self) -> &'static [&'static str] {
        if self.definition.card_type() == CardType::Hotfix { &["postmortem.md"] } else { &[] }
    }
}

#[cfg(test)]
impl FlowTrack {
    /// Builds a track from an explicit definition (tests only).
    #[must_use]
    pub const fn from_definition(definition: TrackDefinition) -> Self {
        Self { definition }
    }
}
