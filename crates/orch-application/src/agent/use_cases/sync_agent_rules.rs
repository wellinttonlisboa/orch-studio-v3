//! Sync Orch steering files into agent CLIs.

use crate::agent::ports::{
    AgentRegistry, AgentRuleSynchronizer, CanonicalRulesLoader, InstalledAgentsStore,
};
use crate::project::ports::ProjectRepository;
use crate::shared::ports::PortError;
use orch_domain::{
    AgentCapabilities, AgentKindSlug, AgentRuleSyncEntry, ProjectId, RuleSyncReport,
};

/// Input for the use case.
pub struct SyncAgentRulesQuery {
    /// Registered project id.
    pub project_id: String,
    /// When set, sync only this agent kind slug.
    pub agent_kind: Option<String>,
}

/// Result of steering file sync.
pub struct SyncAgentRulesOutput {
    /// Aggregated report.
    pub report: RuleSyncReport,
}

/// Syncs Orch canonical rules into provider steering files.
pub struct SyncAgentRulesHandler<'a> {
    projects: &'a dyn ProjectRepository,
    agents: &'a dyn AgentRegistry,
    agent_store: &'a dyn InstalledAgentsStore,
    rules_loader: &'a dyn CanonicalRulesLoader,
}

impl<'a> SyncAgentRulesHandler<'a> {
    /// Creates the handler.
    #[must_use]
    pub const fn new(
        projects: &'a dyn ProjectRepository,
        agents: &'a dyn AgentRegistry,
        agent_store: &'a dyn InstalledAgentsStore,
        rules_loader: &'a dyn CanonicalRulesLoader,
    ) -> Self {
        Self { projects, agents, agent_store, rules_loader }
    }

    /// Executes sync for installed `RULE_SYNC`-capable agents.
    pub async fn handle(
        &self,
        query: SyncAgentRulesQuery,
    ) -> Result<SyncAgentRulesOutput, PortError> {
        let project_id = ProjectId::new(query.project_id.as_str())
            .map_err(|e| PortError::Validation(e.to_string()))?;
        let project = self
            .projects
            .find_by_id(&project_id)
            .await?
            .ok_or_else(|| PortError::Validation("project not found".to_owned()))?;
        let canonical = self.rules_loader.load(&project_id).await?;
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
        for syncer in self.agents.rule_synchronizers() {
            if let Some(expected) = &filter_slug
                && syncer.kind().slug() != expected
            {
                continue;
            }
            let entry =
                self.sync_provider(syncer.as_ref(), &snapshot, project.path(), &canonical).await?;
            let has_activity = !entry.written().is_empty()
                || !entry.unchanged().is_empty()
                || !entry.errors().is_empty();
            if filter_slug.is_some() || has_activity {
                entries.push(entry);
            }
        }

        let report = RuleSyncReport::new(project_id, entries);
        Ok(SyncAgentRulesOutput { report })
    }

    async fn sync_provider(
        &self,
        syncer: &dyn AgentRuleSynchronizer,
        snapshot: &orch_domain::InstalledAgentsSnapshot,
        project_path: &orch_domain::ProjectPath,
        canonical: &orch_domain::CanonicalProjectRules,
    ) -> Result<AgentRuleSyncEntry, PortError> {
        let slug = syncer.kind().slug();
        let Some(detected) = snapshot.agents().iter().find(|a| a.kind().slug() == slug) else {
            return Ok(AgentRuleSyncEntry::new(
                slug.clone(),
                Vec::new(),
                Vec::new(),
                vec!["agent not present in detection snapshot".to_owned()],
            ));
        };
        let caps = detected.capability_profile().capabilities();
        if !caps.contains(AgentCapabilities::RULE_SYNC) {
            return Ok(AgentRuleSyncEntry::new(slug.clone(), Vec::new(), Vec::new(), Vec::new()));
        }
        if !detected.installed() {
            return Ok(AgentRuleSyncEntry::new(
                slug.clone(),
                Vec::new(),
                Vec::new(),
                vec!["agent CLI is not installed".to_owned()],
            ));
        }
        match syncer.sync_rules(project_path, canonical).await {
            Ok(files) => {
                let (written, unchanged) = partition_files(files);
                Ok(AgentRuleSyncEntry::new(slug.clone(), written, unchanged, Vec::new()))
            }
            Err(err) => Ok(AgentRuleSyncEntry::new(
                slug.clone(),
                Vec::new(),
                Vec::new(),
                vec![err.to_string()],
            )),
        }
    }
}

fn partition_files(
    files: Vec<orch_domain::SyncedRuleFile>,
) -> (Vec<orch_domain::SyncedRuleFile>, Vec<orch_domain::SyncedRuleFile>) {
    use orch_domain::SyncedRuleAction;
    let mut written = Vec::new();
    let mut unchanged = Vec::new();
    for file in files {
        match file.action() {
            SyncedRuleAction::Written => written.push(file),
            SyncedRuleAction::Unchanged => unchanged.push(file),
        }
    }
    (written, unchanged)
}

#[cfg(test)]
#[path = "sync_agent_rules_test.rs"]
mod handler_test;
