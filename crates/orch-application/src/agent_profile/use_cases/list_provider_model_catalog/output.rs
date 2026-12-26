//! [`ListProviderModelCatalogOutput`].

use orch_domain::ProviderModelCatalog;

/// `ListProviderModelCatalogOutput`.
pub struct ListProviderModelCatalogOutput {
    /// `items` field.
    pub items: Vec<ProviderModelCatalog>,
}
