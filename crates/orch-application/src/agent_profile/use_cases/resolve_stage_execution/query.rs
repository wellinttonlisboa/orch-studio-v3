//! [`ResolveStageExecutionQuery`].

use orch_domain::StageBinding;

/// Asks how a provider must run a stage of a project.
#[derive(Debug, Clone)]
pub struct ResolveStageExecutionQuery {
    /// Project id.
    pub project_id: String,
    /// Stage to run.
    pub stage: StageBinding,
    /// Provider CLI that will run it.
    pub provider_slug: String,
}
