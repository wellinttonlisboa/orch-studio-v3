//! Wire format of the Stage pipeline.

use application::board::use_cases::get_card_pipeline::GetCardPipelineOutput;
use serde::{Deserialize, Serialize};
use specta::Type;

use super::card_dto::CardDto;
use super::next_card_activity_dto::NextCardActivityDto;

/// One failed attempt of a pipeline step.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct CardPipelineAttemptDto {
    /// Stable reason token.
    pub reason: String,
    /// Duration in milliseconds.
    pub duration_ms: u64,
    /// Whether a later run finished.
    pub retried: bool,
}

/// One step of the Stage pipeline.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct CardPipelineStepDto {
    /// Step token.
    pub step: String,
    /// Status token.
    pub status: String,
    /// CLI slug or `you`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub actor: Option<String>,
    /// Duration in milliseconds.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub duration_ms: Option<u64>,
    /// Failed attempts.
    pub attempts: Vec<CardPipelineAttemptDto>,
    /// Whether this step is a human gate.
    pub human_gate: bool,
}

/// Stage pipeline of a card.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct CardPipelineDto {
    /// The card.
    #[serde(flatten)]
    pub card: CardDto,
    /// Steps in order.
    pub steps: Vec<CardPipelineStepDto>,
    /// How many steps are done.
    pub completed: u8,
    /// Sum of recorded durations.
    pub total_duration_ms: u64,
    /// Current step token.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub current: Option<String>,
    /// Next activity.
    pub next_activity: NextCardActivityDto,
}

impl From<GetCardPipelineOutput> for CardPipelineDto {
    fn from(value: GetCardPipelineOutput) -> Self {
        Self {
            card: CardDto::from(&value.card),
            steps: value
                .pipeline
                .steps
                .into_iter()
                .map(|step| CardPipelineStepDto {
                    step: step.step.as_str().to_owned(),
                    status: step.status.as_str().to_owned(),
                    actor: step.actor,
                    duration_ms: step.duration_ms,
                    attempts: step
                        .attempts
                        .into_iter()
                        .map(|attempt| CardPipelineAttemptDto {
                            reason: attempt.reason,
                            duration_ms: attempt.duration_ms,
                            retried: attempt.retried,
                        })
                        .collect(),
                    human_gate: step.step.is_human_gate(),
                })
                .collect(),
            completed: value.pipeline.completed,
            total_duration_ms: value.pipeline.total_duration_ms,
            current: value.pipeline.current.map(|step| step.as_str().to_owned()),
            next_activity: NextCardActivityDto::from(value.next_activity),
        }
    }
}
