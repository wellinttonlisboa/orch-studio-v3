//! Path parameters shared by both scopes; without a project the server is the person's own.

use orch_application::mcp::use_cases::McpScopeInput;
use serde::Deserialize;

/// Path to a list of servers.
#[derive(Deserialize)]
pub struct ScopePath {
    id: Option<String>,
}

impl ScopePath {
    pub fn scope(self) -> McpScopeInput {
        McpScopeInput { project_id: self.id }
    }
}

/// Path to one server.
#[derive(Deserialize)]
pub struct ServerPath {
    id: Option<String>,
    server_id: String,
}

impl ServerPath {
    pub fn parts(self) -> (McpScopeInput, String) {
        (McpScopeInput { project_id: self.id }, self.server_id)
    }
}
