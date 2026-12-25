//! [`ProviderModelCatalogPort`] outbound port.

use async_trait::async_trait;
use orch_domain::ProviderModelCatalog;

use crate::shared::ports::PortError;

/// Supplies model catalogs for installed CLI providers.
#[async_trait]
pub trait ProviderModelCatalogPort: Send + Sync {
    /// Lists catalogs for active/installed providers.
    async fn list_catalogs(&self) -> Result<Vec<ProviderModelCatalog>, PortError>;
}
