//! [`TrackDefinition`] — skipped phases for a `(CardType, CardSize)` pair.

use super::card_phase::CardPhase;
use super::card_size::CardSize;
use super::card_type::CardType;

/// Static track rules for one card type and size.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TrackDefinition {
    kind: CardType,
    scope: CardSize,
    skipped: &'static [CardPhase],
}

impl TrackDefinition {
    /// Resolves the track for the given type and size.
    #[must_use]
    pub const fn for_card(card_type: CardType, card_size: CardSize) -> Self {
        match card_type {
            CardType::Hotfix => Self {
                kind: card_type,
                scope: card_size,
                skipped: &[
                    CardPhase::Analysis,
                    CardPhase::TestDesign,
                    CardPhase::Tasks,
                    CardPhase::Prompts,
                ],
            },
            CardType::Feature | CardType::Chore => Self::feature_track(card_type, card_size),
            CardType::Bug => Self::bug_track(card_type, card_size),
        }
    }

    const fn feature_track(kind: CardType, scope: CardSize) -> Self {
        let skipped: &[CardPhase] = match scope {
            CardSize::Small => &[CardPhase::Analysis, CardPhase::TestDesign],
            CardSize::Medium => &[CardPhase::TestDesign],
            CardSize::Large => &[],
        };
        Self { kind, scope, skipped }
    }

    const fn bug_track(kind: CardType, scope: CardSize) -> Self {
        let skipped: &[CardPhase] = match scope {
            CardSize::Small => &[CardPhase::Analysis, CardPhase::TestDesign],
            CardSize::Medium => &[CardPhase::Analysis, CardPhase::TestDesign, CardPhase::Prompts],
            CardSize::Large => &[CardPhase::Prompts],
        };
        Self { kind, scope, skipped }
    }

    /// Card type for this track.
    #[must_use]
    pub const fn card_type(self) -> CardType {
        self.kind
    }

    /// Card size for this track.
    #[must_use]
    pub const fn card_size(self) -> CardSize {
        self.scope
    }

    /// Phases not executed on this track.
    #[must_use]
    pub const fn skipped_phases(self) -> &'static [CardPhase] {
        self.skipped
    }
}

#[cfg(test)]
impl TrackDefinition {
    /// Track definition with homolog skipped (planner tests only).
    #[must_use]
    pub const fn test_without_homolog() -> Self {
        Self {
            kind: CardType::Feature,
            scope: CardSize::Small,
            skipped: &[CardPhase::Analysis, CardPhase::TestDesign, CardPhase::Homolog],
        }
    }
}
