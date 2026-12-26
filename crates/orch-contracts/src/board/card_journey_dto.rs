use orch_application::board::use_cases::get_card_journey::GetCardJourneyOutput;
use serde::{Deserialize, Serialize};
use specta::Type;

use super::card_dto::CardDto;
use super::card_stage_dto::CardStageDto;
use super::next_card_activity_dto::NextCardActivityDto;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct CardJourneyDto {
    #[serde(flatten)]
    pub card: CardDto,
    pub board_column: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub needs_you_reason: Option<String>,
    pub stages: Vec<CardStageDto>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pending_gate: Option<String>,
    pub next_activity: NextCardActivityDto,
}

impl From<GetCardJourneyOutput> for CardJourneyDto {
    fn from(value: GetCardJourneyOutput) -> Self {
        Self {
            card: CardDto::from(&value.card),
            board_column: value.projection.column.as_str().to_owned(),
            needs_you_reason: value
                .projection
                .needs_you_reason
                .map(|reason| reason.as_str().to_owned()),
            stages: value.stages.into_iter().map(CardStageDto::from).collect(),
            pending_gate: value.pending_gate.map(|gate| gate.as_str().to_owned()),
            next_activity: NextCardActivityDto::from(value.next_activity),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Type)]
pub struct TransitionCardStageBody {
    pub stage: String,
}
