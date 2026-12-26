//! [`ListProviderModelCatalogHandler`].

use super::output::ListProviderModelCatalogOutput;
use super::query::ListProviderModelCatalogQuery;
use crate::agent_profile::ports::ProviderModelCatalogPort;
use crate::shared::ports::PortError;

/// `ListProviderModelCatalogHandler`.
pub struct ListProviderModelCatalogHandler<'a> {
    catalog: &'a dyn ProviderModelCatalogPort,
}

impl<'a> ListProviderModelCatalogHandler<'a> {
    /// Returns `new`.
    pub const fn new(catalog: &'a dyn ProviderModelCatalogPort) -> Self {
        Self { catalog }
    }

    /// Executes the use case.
    pub async fn handle(
        &self,
        _query: ListProviderModelCatalogQuery,
    ) -> Result<ListProviderModelCatalogOutput, PortError> {
        let mut items = self.catalog.list_catalogs().await?;
        items.sort_by(|a, b| a.provider_id().as_str().cmp(b.provider_id().as_str()));
        Ok(ListProviderModelCatalogOutput { items })
    }
}
