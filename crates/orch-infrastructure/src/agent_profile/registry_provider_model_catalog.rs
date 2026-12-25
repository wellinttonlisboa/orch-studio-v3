//! [`ProviderModelCatalogPort`] combining detection + static catalogs.

use std::sync::Arc;

use orch_application::agent::ports::InstalledAgentsStore;
use orch_application::agent_profile::ports::ProviderModelCatalogPort;
use orch_application::shared::ports::PortError;
use orch_domain::{AgentKindSlug, ProviderModelCatalog};

use super::static_provider_models::models_for_provider;

/// Live catalog adapter filtered to installed CLIs.
pub struct RegistryProviderModelCatalog {
    agents: Arc<dyn InstalledAgentsStore>,
}

impl RegistryProviderModelCatalog {
    #[must_use]
    pub fn new(agents: Arc<dyn InstalledAgentsStore>) -> Self {
        Self { agents }
    }
}

#[async_trait::async_trait]
impl ProviderModelCatalogPort for RegistryProviderModelCatalog {
    async fn list_catalogs(&self) -> Result<Vec<ProviderModelCatalog>, PortError> {
        let snapshot = self.agents.list_installed().await?;
        let mut catalogs = Vec::new();
        for agent in snapshot.agents() {
            if !agent.installed() {
                continue;
            }
            let slug = agent.kind().slug().as_str();
            let provider_id = AgentKindSlug::new(slug.to_owned())
                .map_err(|e| PortError::Repository(e.to_string()))?;
            let models = models_for_provider(slug);
            catalogs.push(ProviderModelCatalog::new(
                provider_id,
                agent.kind().label().to_owned(),
                models,
            ));
        }
        if !catalogs.iter().any(|c| c.provider_id().as_str() == "generic") {
            let provider_id =
                AgentKindSlug::new("generic").map_err(|e| PortError::Repository(e.to_string()))?;
            catalogs.push(ProviderModelCatalog::new(
                provider_id,
                "Generic fallback",
                models_for_provider("generic"),
            ));
        }
        Ok(catalogs)
    }
}
