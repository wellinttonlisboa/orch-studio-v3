use orch_domain::CardStageView;
use serde::{Deserialize, Serialize};
use specta::Type;

/// One stage of a card and how far it is.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct CardStageDto {
    pub stage: String,
    pub progress: String,
}

impl From<CardStageView> for CardStageDto {
    fn from(value: CardStageView) -> Self {
        Self {
            stage: value.stage.as_str().to_owned(),
            progress: value.progress.as_str().to_owned(),
        }
    }
}
