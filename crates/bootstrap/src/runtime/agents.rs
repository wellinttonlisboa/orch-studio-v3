//! Agent CLIs, their profiles, and the agent of each stage.

use super::Runtime;
use super::foundation::Foundation;
use super::project::ProjectPorts;
use super::test_doubles::TestDoubles;
use application::agent::ports::{AgentRegistry, CanonicalRulesLoader, InstalledAgentsStore};
use application::agent_profile::StageAgentReader;
use application::agent_profile::ports::{
    AgentProfileRepository, ProjectAgentOverrideStore, ProviderModelCatalogPort,
    StageAgentsRepository,
};
use application::agent_run::ports::AgentRunRegistry;
use infrastructure::agent::canonical_rules::FsCanonicalRulesLoader;
use infrastructure::agent::{
    AgentCommands, BuiltinAgentRegistry, CachedInstalledAgentsStore, CapabilityProbeCache,
    DetectionServices, InstalledAgentCommands, SearchPathResolver,
};
use infrastructure::agent_profile::{
    FileStageAgentsRepository, RegistryProviderModelCatalog, SqliteAgentProfileRepository,
    TomlProjectAgentOverrideStore,
};
use infrastructure::agent_run::InMemoryAgentRunRegistry;
use std::sync::Arc;

/// Agent CLIs, their profiles, and the agent of each stage.
pub(super) struct AgentPorts {
    pub(super) agents: Arc<dyn AgentRegistry>,
    pub(super) agent_store: Arc<dyn InstalledAgentsStore>,
    pub(super) agent_profiles: Arc<dyn AgentProfileRepository>,
    pub(super) project_agent_overrides: Arc<dyn ProjectAgentOverrideStore>,
    pub(super) provider_model_catalog: Arc<dyn ProviderModelCatalogPort>,
    pub(super) canonical_rules: Arc<dyn CanonicalRulesLoader>,
    pub(super) stage_agents: Arc<dyn StageAgentsRepository>,
    pub(super) agent_run_registry: Arc<dyn AgentRunRegistry>,
}

impl AgentPorts {
    /// How to start the CLIs that are installed.
    pub(super) fn commands(
        &self,
        base: &Foundation,
        doubles: &TestDoubles,
    ) -> Arc<dyn AgentCommands> {
        doubles.agent_commands.clone().unwrap_or_else(|| {
            let run_files = base.config_dir.join("runs");
            Arc::new(InstalledAgentCommands::new(Arc::clone(&self.agents), run_files))
        })
    }

    pub(super) async fn wire(base: &Foundation, project: &ProjectPorts) -> Self {
        let capability_cache =
            Arc::new(CapabilityProbeCache::with_config_dir(base.config_dir.clone()));
        capability_cache.warm_from_disk().await;
        let detection_services = Arc::new(DetectionServices {
            search_path: Arc::new(SearchPathResolver::new()),
            capability_cache,
            clock: Arc::clone(&base.clock),
        });
        let agents: Arc<dyn AgentRegistry> =
            Arc::new(BuiltinAgentRegistry::new(Arc::clone(&detection_services)));
        let agent_run_registry: Arc<dyn AgentRunRegistry> =
            Arc::new(InMemoryAgentRunRegistry::new());
        let agent_store: Arc<dyn InstalledAgentsStore> = Arc::new(CachedInstalledAgentsStore::new(
            Arc::clone(&agents),
            Arc::clone(&detection_services.search_path),
            Arc::clone(&base.clock),
        ));
        let agent_profiles: Arc<dyn AgentProfileRepository> =
            Arc::new(SqliteAgentProfileRepository::new(base.database.clone()));
        let project_agent_overrides: Arc<dyn ProjectAgentOverrideStore> =
            Arc::new(TomlProjectAgentOverrideStore::new(Arc::clone(&project.projects)));
        let provider_model_catalog: Arc<dyn ProviderModelCatalogPort> =
            Arc::new(RegistryProviderModelCatalog::new(Arc::clone(&agent_store)));
        let canonical_rules: Arc<dyn CanonicalRulesLoader> =
            Arc::new(FsCanonicalRulesLoader::new(Arc::clone(&project.projects)));
        let stage_agents: Arc<dyn StageAgentsRepository> = Arc::new(
            FileStageAgentsRepository::new(base.config_dir.clone(), Arc::clone(&project.projects)),
        );
        Self {
            agents,
            agent_store,
            agent_profiles,
            project_agent_overrides,
            provider_model_catalog,
            canonical_rules,
            stage_agents,
            agent_run_registry,
        }
    }
}

impl Runtime {
    /// Agent registry port.
    #[must_use]
    pub fn agents(&self) -> &dyn AgentRegistry {
        self.agents.agents.as_ref()
    }

    /// Cached installed agents snapshot store.
    #[must_use]
    pub fn agent_store(&self) -> &dyn InstalledAgentsStore {
        self.agents.agent_store.as_ref()
    }

    /// Shared store of the agents of this computer.
    #[must_use]
    pub fn agent_store_arc(&self) -> Arc<dyn InstalledAgentsStore> {
        Arc::clone(&self.agents.agent_store)
    }

    /// Global agent profile repository.
    #[must_use]
    pub fn agent_profiles(&self) -> &dyn AgentProfileRepository {
        self.agents.agent_profiles.as_ref()
    }

    /// Per-project agent override store.
    #[must_use]
    pub fn project_agent_overrides(&self) -> &dyn ProjectAgentOverrideStore {
        self.agents.project_agent_overrides.as_ref()
    }

    /// Provider model catalog port.
    #[must_use]
    pub fn provider_model_catalog(&self) -> &dyn ProviderModelCatalogPort {
        self.agents.provider_model_catalog.as_ref()
    }

    /// Canonical project rules loader for steering sync.
    #[must_use]
    pub fn canonical_rules(&self) -> &dyn CanonicalRulesLoader {
        self.agents.canonical_rules.as_ref()
    }

    /// Agent run registry port.
    #[must_use]
    pub fn agent_run_registry(&self) -> &dyn AgentRunRegistry {
        self.agents.agent_run_registry.as_ref()
    }

    /// Shared agent run registry handle for parallel hub assembly.
    #[must_use]
    pub fn agent_run_registry_arc(&self) -> Arc<dyn AgentRunRegistry> {
        Arc::clone(&self.agents.agent_run_registry)
    }

    /// Reader of what decides the agent of each stage.
    #[must_use]
    pub fn stage_agent_reader(&self) -> StageAgentReader<'_> {
        StageAgentReader {
            projects: self.projects(),
            profiles: self.agent_profiles(),
            overrides: self.project_agent_overrides(),
            stage_agents: self.agents.stage_agents.as_ref(),
        }
    }
}
