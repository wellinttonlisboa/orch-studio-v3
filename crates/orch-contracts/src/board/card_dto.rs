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
}

impl From<Card> for CardDto {
    fn from(value: Card) -> Self {
        Self {
            id: value.id().as_str().to_owned(),
            title: value.title().to_owned(),
            description: value.description().to_owned(),
            status: value.status().as_str().to_owned(),
        }
    }
}

impl From<&Card> for CardDto {
    fn from(value: &Card) -> Self {
        Self {
            id: value.id().as_str().to_owned(),
            title: value.title().to_owned(),
            description: value.description().to_owned(),
            status: value.status().as_str().to_owned(),
        }
    }
}
