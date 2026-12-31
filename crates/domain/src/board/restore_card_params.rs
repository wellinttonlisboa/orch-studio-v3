//! Parameters for rehydrating a persisted [`super::card::Card`].

use super::approved_human_gates::ApprovedHumanGates;
use super::card_id::CardId;
use super::card_size::CardSize;
use super::card_stage::CardStage;
/// Input for [`super::card::Card::restore`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RestoreCardParams {
    /// Stable card identifier.
    pub id: CardId,
    /// Short display id, when stored.
    pub human_id: Option<super::card_human_id::CardHumanId>,
    /// Title.
    pub title: String,
    /// Description.
    pub description: String,
    /// Scope controlling active stages.
    pub card_size: CardSize,
    /// Where the card stands.
    pub stage: CardStage,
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
