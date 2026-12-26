//! [`BeginMcpSignInQuery`].

use crate::mcp::ports::{McpSignInApp, McpSignInWords};
use crate::mcp::use_cases::McpScopeInput;

/// Starts signing in to a server.
pub struct BeginMcpSignInQuery {
    /// Scope selector.
    pub scope: McpScopeInput,
    /// Server id.
    pub server_id: String,
    /// App the person registered with the service.
    pub app: Option<McpSignInApp>,
    /// Words of the page the browser ends on.
    pub words: McpSignInWords,
}
