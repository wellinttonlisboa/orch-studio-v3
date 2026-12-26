//! Parameters for rehydrating a persisted [`super::card::Card`].

use super::approved_human_gates::ApprovedHumanGates;
use super::card_id::CardId;
use super::card_phase::CardPhase;
use super::card_size::CardSize;
use super::card_status::CardStatus;
use super::card_type::CardType;
/// Input for [`super::card::Card::restore`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RestoreCardParams {
    /// Stable card identifier.
    pub id: CardId,
    /// Title.
    pub title: String,
    /// Description.
    pub description: String,
    /// Kanban column status.
    pub status: CardStatus,
    /// Delivery category.
    pub card_type: CardType,
    /// Scope controlling active phases.
    pub card_size: CardSize,
    /// Current pipeline phase (any stored value is accepted).
    pub phase: CardPhase,
    /// Optional sprint link.
    pub sprint_id: Option<String>,
    /// Canonical spec directory relative path.
    pub spec_dir: String,
    /// Human gates already approved on this card.
    pub approved_gates: ApprovedHumanGates,
    /// Optional owner handle for **Mine** board filters.
    pub owner_handle: Option<String>,
    /// Attached delivery label ids.
    pub label_ids: Vec<String>,
}

impl RestoreCardParams {
    /// Builds restore params with orchestration defaults for legacy rows.
    #[must_use]
    pub fn with_orchestration_defaults(
        id: CardId,
        title: String,
        description: String,
        status: CardStatus,
    ) -> Self {
        let spec_dir = super::spec_dir::canonical_spec_dir(&id);
        Self {
            id,
            title,
            description,
            status,
            card_type: CardType::default(),
            card_size: CardSize::default(),
            phase: CardPhase::Specify,
            sprint_id: None,
            spec_dir,
            approved_gates: ApprovedHumanGates::new(),
            owner_handle: None,
            label_ids: Vec::new(),
        }
    }
}
