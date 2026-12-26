//! [`AddCatalogMcpServerQuery`].

use std::collections::BTreeMap;

use crate::mcp::use_cases::McpScopeInput;

/// Adds a recommended server.
pub struct AddCatalogMcpServerQuery {
    /// Scope selector.
    pub scope: McpScopeInput,
    /// Id in the catalog.
    pub entry_id: String,
    /// Typed values, by input id.
    pub values: BTreeMap<String, String>,
}
