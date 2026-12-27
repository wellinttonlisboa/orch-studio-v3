//! Install agent hooks use case.

use crate::agent::flow_hook_command::flow_check_command;
use crate::agent::ports::{AgentHookInstaller, AgentRegistry, InstalledAgentsStore};
use crate::project::ports::ProjectRepository;
use crate::shared::ports::PortError;
use crate::system::ports::TerminalCommand;
use domain::{AgentCapabilities, AgentHookEntry, AgentKindSlug, HookInstallReport, ProjectId};

/// Input for the use case.
pub struct InstallAgentHooksQuery {
    /// Registered project id.
    pub project_id: String,
    /// When set, install hooks only for this agent kind slug.
    pub agent_kind: Option<String>,
}

/// Hook install report for the project.
pub struct InstallAgentHooksOutput {
    /// Per-agent install results.
    pub report: HookInstallReport,
}

/// Installs Code Studio flow hooks for capable agents in a project.
pub struct InstallAgentHooksHandler<'a> {
    projects: &'a dyn ProjectRepository,
    agents: &'a dyn AgentRegistry,
    agent_store: &'a dyn InstalledAgentsStore,
    command: &'a dyn TerminalCommand,
}

impl<'a> InstallAgentHooksHandler<'a> {
    /// Creates the handler.
    #[must_use]
    pub const fn new(
        projects: &'a dyn ProjectRepository,
        agents: &'a dyn AgentRegistry,
        agent_store: &'a dyn InstalledAgentsStore,
        command: &'a dyn TerminalCommand,
    ) -> Self {
        Self { projects, agents, agent_store, command }
    }

    /// Applies hook files for each matching agent kind.
    pub async fn handle(
        &self,
        query: InstallAgentHooksQuery,
    ) -> Result<InstallAgentHooksOutput, PortError> {
        let project_id = ProjectId::new(query.project_id.as_str()).map_err(PortError::rejected)?;
        let project = self
            .projects
            .find_by_id(&project_id)
            .await?
            .ok_or_else(|| PortError::missing("project.not_found", ""))?;
        let mut snapshot = self.agent_store.list_installed().await?;
        if snapshot.agents().is_empty() {
            snapshot = self.agent_store.rescan_installed().await?;
        }
        let filter_slug = query
            .agent_kind
            .as_deref()
            .map(AgentKindSlug::new)
            .transpose()
            .map_err(PortError::rejected)?;
        let cli_command =
            flow_check_command(&project_id, &self.command.installed().await.unwrap_or_default());
        let mut entries = Vec::new();
        for installer in self.agents.hook_installers() {
            if let Some(expected) = &filter_slug
                && installer.kind().slug() != expected
            {
                continue;
            }
            let entry = self
                .install_provider(installer.as_ref(), &snapshot, project.path(), &cli_command)
                .await?;
            if filter_slug.is_some() || !entry.files().is_empty() || !entry.errors().is_empty() {
                entries.push(entry);
            }
        }
        Ok(InstallAgentHooksOutput { report: HookInstallReport::new(project_id, entries) })
    }

    async fn install_provider(
        &self,
        installer: &dyn AgentHookInstaller,
        snapshot: &domain::InstalledAgentsSnapshot,
        project_path: &domain::ProjectPath,
        cli_command: &str,
    ) -> Result<AgentHookEntry, PortError> {
        let slug = installer.kind().slug();
        let installed_agent = snapshot.agents().iter().find(|a| a.kind().slug() == slug);
        let hooks_cap = AgentCapabilities::HOOKS;
        if installed_agent
            .is_none_or(|a| !a.capability_profile().capabilities().contains(hooks_cap))
        {
            return Ok(AgentHookEntry::new(
                slug.clone(),
                vec![],
                false,
                vec!["agent missing HOOKS capability".to_owned()],
            ));
        }
        match installer.install_hooks(project_path, cli_command).await {
            Ok(files) => Ok(AgentHookEntry::new(slug.clone(), files, true, vec![])),
            Err(err) => Ok(AgentHookEntry::new(slug.clone(), vec![], false, vec![err.to_string()])),
        }
    }
}
