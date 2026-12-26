use orch_domain::CardJourneyStepView;
use serde::{Deserialize, Serialize};
use specta::Type;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct CardJourneyStepDto {
    pub step: String,
    pub status: String,
}

impl From<CardJourneyStepView> for CardJourneyStepDto {
    fn from(value: CardJourneyStepView) -> Self {
        Self { step: value.step.as_str().to_owned(), status: value.status.as_str().to_owned() }
    }
}
