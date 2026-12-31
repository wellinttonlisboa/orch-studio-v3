//! [`PipelineRun`] — one agent run used to fill a pipeline step.

use super::card_stage::CardStage;
use crate::agent_run::AgentRunStatus;

/// Facts of one run that the pipeline reads.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PipelineRun {
    /// Stage the run worked on, when it had one.
    pub stage: Option<CardStage>,
    /// CLI that ran.
    pub provider_slug: String,
    /// How the run ended.
    pub status: AgentRunStatus,
    /// Start, milliseconds since UNIX epoch.
    pub started_at_unix_ms: u64,
    /// End, when the run finished.
    pub finished_at_unix_ms: Option<u64>,
}
