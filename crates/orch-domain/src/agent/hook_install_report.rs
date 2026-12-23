//! [`HookInstallReport`] after hook install/remove across providers.

use super::agent_hook_entry::AgentHookEntry;
use crate::project::ProjectId;

/// Aggregated hook operation for a project.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HookInstallReport {
    project_id: ProjectId,
    entries: Vec<AgentHookEntry>,
}

impl HookInstallReport {
    /// Aggregates provider entries for one project.
    #[must_use]
    pub fn new(project_id: ProjectId, entries: Vec<AgentHookEntry>) -> Self {
        Self { project_id, entries }
    }

    /// Project the hooks belong to.
    #[must_use]
    pub fn project_id(&self) -> &ProjectId {
        &self.project_id
    }

    /// Per-agent hook operation results.
    #[must_use]
    pub fn entries(&self) -> &[AgentHookEntry] {
        &self.entries
    }
}
