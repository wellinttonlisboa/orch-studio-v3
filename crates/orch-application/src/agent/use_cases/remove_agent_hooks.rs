//! Remove agent hooks use case.

use crate::agent::ports::{AgentRegistry, InstalledAgentsStore};
use crate::project::ports::ProjectRepository;
use crate::shared::ports::PortError;
use orch_domain::{AgentCapabilities, AgentHookEntry, AgentKindSlug, HookInstallReport, ProjectId};

/// Input for the use case.
pub struct RemoveAgentHooksQuery {
    /// Registered project id.
    pub project_id: String,
    /// When set, remove hooks only for this agent kind slug.
    pub agent_kind: Option<String>,
}

/// Hook removal report for the project.
pub struct RemoveAgentHooksOutput {
    /// Per-agent removal results.
    pub report: HookInstallReport,
}

/// Removes Orch flow hooks from capable agents in a project.
pub struct RemoveAgentHooksHandler<'a> {
    projects: &'a dyn ProjectRepository,
    agents: &'a dyn AgentRegistry,
    agent_store: &'a dyn InstalledAgentsStore,
}

impl<'a> RemoveAgentHooksHandler<'a> {
    /// Creates the handler.
    #[must_use]
    pub const fn new(
        projects: &'a dyn ProjectRepository,
        agents: &'a dyn AgentRegistry,
        agent_store: &'a dyn InstalledAgentsStore,
    ) -> Self {
        Self { projects, agents, agent_store }
    }

    /// Removes hook files for each matching agent kind.
    pub async fn handle(
        &self,
        query: RemoveAgentHooksQuery,
    ) -> Result<RemoveAgentHooksOutput, PortError> {
        let project_id = ProjectId::new(query.project_id.as_str())
            .map_err(|e| PortError::Validation(e.to_string()))?;
        let project = self
            .projects
            .find_by_id(&project_id)
            .await?
            .ok_or_else(|| PortError::Validation("project not found".to_owned()))?;
        let mut snapshot = self.agent_store.list_installed().await?;
        if snapshot.agents().is_empty() {
            snapshot = self.agent_store.rescan_installed().await?;
        }
        let filter_slug = query
            .agent_kind
            .as_deref()
            .map(AgentKindSlug::new)
            .transpose()
            .map_err(|e| PortError::Validation(e.to_string()))?;
        let mut entries = Vec::new();
        for installer in self.agents.hook_installers() {
            if let Some(expected) = &filter_slug
                && installer.kind().slug() != expected
            {
                continue;
            }
            let slug = installer.kind().slug();
            let detected = snapshot.agents().iter().find(|a| a.kind().slug() == slug);
            let hooks_cap = AgentCapabilities::HOOKS;
            if detected.is_none_or(|a| !a.capability_profile().capabilities().contains(hooks_cap)) {
                continue;
            }
            match installer.remove_hooks(project.path()).await {
                Ok(files) => entries.push(AgentHookEntry::new(slug.clone(), files, false, vec![])),
                Err(err) => entries.push(AgentHookEntry::new(
                    slug.clone(),
                    vec![],
                    false,
                    vec![err.to_string()],
                )),
            }
        }
        Ok(RemoveAgentHooksOutput { report: HookInstallReport::new(project_id, entries) })
    }
}
