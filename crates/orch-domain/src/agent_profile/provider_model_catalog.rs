//! [`ProviderModelCatalog`] per installed CLI provider.

use crate::AgentKindSlug;

use super::model_entry::ModelEntry;

/// Models and capabilities exposed by one CLI provider.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProviderModelCatalog {
    provider_id: AgentKindSlug,
    provider_label: String,
    models: Vec<ModelEntry>,
}

impl ProviderModelCatalog {
    /// Builds a catalog snapshot for one provider.
    pub fn new(
        provider_id: AgentKindSlug,
        provider_label: impl Into<String>,
        models: Vec<ModelEntry>,
    ) -> Self {
        Self { provider_id, provider_label: provider_label.into(), models }
    }

    #[must_use]
    /// Returns `provider_id`.
    pub fn provider_id(&self) -> &AgentKindSlug {
        &self.provider_id
    }

    #[must_use]
    /// Returns `provider_label`.
    pub fn provider_label(&self) -> &str {
        &self.provider_label
    }

    #[must_use]
    /// Returns `models`.
    pub fn models(&self) -> &[ModelEntry] {
        &self.models
    }
}
