use orch_application::board::use_cases::get_card_journey::GetCardJourneyOutput;
use serde::{Deserialize, Serialize};
use specta::Type;

use super::card_dto::CardDto;
use super::card_journey_step_dto::CardJourneyStepDto;
use super::next_card_activity_dto::NextCardActivityDto;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct CardJourneyDto {
    #[serde(flatten)]
    pub card: CardDto,
    pub current_step: String,
    pub steps: Vec<CardJourneyStepDto>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pending_gate: Option<String>,
    pub next_activity: NextCardActivityDto,
}

impl From<GetCardJourneyOutput> for CardJourneyDto {
    fn from(value: GetCardJourneyOutput) -> Self {
        Self {
            card: CardDto::from(&value.card),
            current_step: value.current_step.as_str().to_owned(),
            steps: value.steps.into_iter().map(CardJourneyStepDto::from).collect(),
            pending_gate: value.pending_gate.map(|gate| gate.as_str().to_owned()),
            next_activity: NextCardActivityDto::from(value.next_activity),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Type)]
pub struct TransitionCardJourneyStepBody {
    pub step: String,
    #[serde(default)]
    pub reopen: bool,
}
