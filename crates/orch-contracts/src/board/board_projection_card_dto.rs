//! One card on the projected board.

use orch_application::board::use_cases::get_board_projection::BoardProjectionCard;
use serde::{Deserialize, Serialize};
use specta::Type;

use super::card_dto::CardDto;
use super::card_journey_step_dto::CardJourneyStepDto;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct BoardProjectionCardDto {
    #[serde(flatten)]
    pub card: CardDto,
    pub board_column: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub needs_you_reason: Option<String>,
    pub journey_steps: Vec<CardJourneyStepDto>,
    pub pending_approval_count: u32,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub agent_profile_slug: Option<String>,
    pub labels: Vec<CardLabelChipDto>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct CardLabelChipDto {
    pub id: String,
    pub name: String,
    pub swatch: String,
}

impl From<BoardProjectionCard> for BoardProjectionCardDto {
    fn from(value: BoardProjectionCard) -> Self {
        Self {
            card: CardDto::from(&value.card),
            board_column: value.projection.column.as_str().to_owned(),
            needs_you_reason: value
                .projection
                .needs_you_reason
                .map(|reason| reason.as_str().to_owned()),
            journey_steps: value.journey_steps.into_iter().map(CardJourneyStepDto::from).collect(),
            pending_approval_count: value.pending_approval_count,
            agent_profile_slug: value.agent_profile_slug,
            labels: value
                .label_tokens
                .into_iter()
                .map(|(id, name, swatch)| CardLabelChipDto { id, name, swatch })
                .collect(),
        }
    }
}
