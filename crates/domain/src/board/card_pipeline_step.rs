//! [`CardPipelineStep`] — one row of the Stage pipeline.

use super::pipeline_attempt::PipelineAttempt;
use super::pipeline_step::PipelineStep;
use super::pipeline_step_status::PipelineStepStatus;

/// One step of a card's Stage pipeline.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CardPipelineStep {
    /// Which step.
    pub step: PipelineStep,
    /// How it stands.
    pub status: PipelineStepStatus,
    /// CLI or person that did or will do the step, when known.
    pub actor: Option<String>,
    /// Time spent, in milliseconds, when recorded.
    pub duration_ms: Option<u64>,
    /// Failed attempts of this step, oldest first.
    pub attempts: Vec<PipelineAttempt>,
}
