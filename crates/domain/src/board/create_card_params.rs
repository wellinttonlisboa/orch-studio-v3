//! Parameters for creating a new [`super::card::Card`].

use super::card_id::CardId;
use super::card_size::CardSize;

/// Input for [`super::card::Card::create`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CreateCardParams {
    /// Stable card identifier.
    pub id: CardId,
    /// Non-empty title.
    pub title: String,
    /// Optional initial description.
    pub description: Option<String>,
    /// Scope controlling active stages.
    pub card_size: CardSize,
    /// Optional sprint link.
    pub sprint_id: Option<String>,
    /// Optional owner handle for **Mine** board filters.
    pub owner_handle: Option<String>,
}
