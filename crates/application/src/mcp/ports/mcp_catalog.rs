//! [`McpCatalog`] outbound port.

use domain::McpCatalogEntry;

/// Servers Code Studio recommends.
pub trait McpCatalog: Send + Sync {
    /// Every recommended server.
    fn entries(&self) -> &[McpCatalogEntry];
}
