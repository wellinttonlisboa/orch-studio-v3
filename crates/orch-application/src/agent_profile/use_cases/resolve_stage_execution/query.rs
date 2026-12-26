//! [`ResolveStageExecutionQuery`].

use orch_domain::CardStage;

/// Asks how a provider must run a stage of a project.
#[derive(Debug, Clone)]
pub struct ResolveStageExecutionQuery {
    /// Project id.
    pub project_id: String,
    /// Stage to run.
    pub stage: CardStage,
    /// Provider CLI that will run it.
    pub provider_slug: String,
}
