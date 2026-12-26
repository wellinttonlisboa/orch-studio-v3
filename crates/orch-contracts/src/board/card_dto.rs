//! Card transport contract.

use orch_domain::Card;
use serde::{Deserialize, Serialize};
use specta::Type;

/// Board card on the wire.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct CardDto {
    /// Stable card id.
    pub id: String,
    /// Card title.
    pub title: String,
    /// Optional description for guardrails and detail UI.
    pub description: String,
    /// Column status token.
    pub status: String,
    /// Delivery type token (`feature`, `bug`, `hotfix`).
    pub card_type: String,
    /// Scope token (`small`, `medium`, `large`).
    pub card_size: String,
    /// Current pipeline phase token.
    pub phase: String,
    /// Active phase tokens for this card's track.
    pub active_phases: Vec<String>,
    /// Linked sprint id when assigned.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sprint_id: Option<String>,
    /// Relative spec directory (`.orch-v3/specs/<id>`).
    pub spec_dir: String,
    /// Approved human gate tokens in pipeline order.
    pub approved_gates: Vec<String>,
    /// Optional owner handle for board **Mine** filter.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub owner_handle: Option<String>,
    /// Attached delivery label ids.
    pub label_ids: Vec<String>,
}

impl CardDto {
    fn from_card(card: &Card) -> Self {
        Self {
            id: card.id().as_str().to_owned(),
            title: card.title().to_owned(),
            description: card.description().to_owned(),
            status: card.status().as_str().to_owned(),
            card_type: card.card_type().as_str().to_owned(),
            card_size: card.card_size().as_str().to_owned(),
            phase: card.phase().as_str().to_owned(),
            active_phases: card
                .active_phases()
                .into_iter()
                .map(|phase| phase.as_str().to_owned())
                .collect(),
            sprint_id: card.sprint_id().map(str::to_owned),
            spec_dir: card.spec_dir().to_owned(),
            approved_gates: card.approved_gates().tokens().into_iter().map(str::to_owned).collect(),
            owner_handle: card.owner_handle().map(str::to_owned),
            label_ids: card.label_ids().to_vec(),
        }
    }
}

impl From<Card> for CardDto {
    fn from(value: Card) -> Self {
        Self::from_card(&value)
    }
}

impl From<&Card> for CardDto {
    fn from(value: &Card) -> Self {
        Self::from_card(value)
    }
}
