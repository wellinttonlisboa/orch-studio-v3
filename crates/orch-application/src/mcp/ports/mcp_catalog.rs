//! [`McpCatalog`] outbound port.

use orch_domain::McpCatalogEntry;

/// Servers Orch recommends.
pub trait McpCatalog: Send + Sync {
    /// Every recommended server.
    fn entries(&self) -> &[McpCatalogEntry];
}
