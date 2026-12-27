//! [`TrackDefinition`] — skipped stages for a `(CardType, CardSize)` pair.

use super::card_size::CardSize;
use super::card_stage::CardStage;
use super::card_type::CardType;

/// Static track rules for one card type and size.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TrackDefinition {
    kind: CardType,
    scope: CardSize,
    skipped: &'static [CardStage],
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
                    CardStage::Analysis,
                    CardStage::TestDesign,
                    CardStage::Tasks,
                    CardStage::Prompts,
                ],
            },
            CardType::Feature | CardType::Chore => Self::feature_track(card_type, card_size),
            CardType::Bug => Self::bug_track(card_type, card_size),
        }
    }

    const fn feature_track(kind: CardType, scope: CardSize) -> Self {
        let skipped: &[CardStage] = match scope {
            CardSize::Small => &[CardStage::Analysis, CardStage::TestDesign],
            CardSize::Medium => &[CardStage::TestDesign],
            CardSize::Large => &[],
        };
        Self { kind, scope, skipped }
    }

    const fn bug_track(kind: CardType, scope: CardSize) -> Self {
        let skipped: &[CardStage] = match scope {
            CardSize::Small => &[CardStage::Analysis, CardStage::TestDesign],
            CardSize::Medium => &[CardStage::Analysis, CardStage::TestDesign, CardStage::Prompts],
            CardSize::Large => &[CardStage::Prompts],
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

    /// Stages not executed on this track.
    #[must_use]
    pub const fn skipped_stages(self) -> &'static [CardStage] {
        self.skipped
    }
}
