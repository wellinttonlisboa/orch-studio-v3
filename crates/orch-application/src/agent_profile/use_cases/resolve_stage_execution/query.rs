//! [`ResolveStageExecutionQuery`].

use orch_domain::CardStage;

/// Asks who runs a stage of a project and how.
#[derive(Debug, Clone)]
pub struct ResolveStageExecutionQuery {
    /// Project id.
    pub project_id: String,
    /// Stage to run.
    pub stage: CardStage,
    /// Agent for this run only.
    pub profile_slug: Option<String>,
    /// CLI for this run only.
    pub provider_slug: Option<String>,
}
