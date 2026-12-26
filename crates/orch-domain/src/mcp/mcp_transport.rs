//! [`McpTransport`] connection settings.

use super::error::McpError;

/// How Orch reaches an MCP server for probing and tooling.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum McpTransport {
    /// Child process speaking JSON-RPC over stdio.
    Stdio {
        /// Executable name or path.
        command: String,
        /// Arguments passed verbatim.
        args: Vec<String>,
        /// Extra environment entries (`KEY=value`).
        env: Vec<String>,
    },
    /// Remote MCP over HTTP POST (JSON-RPC).
    Http {
        /// Endpoint URL.
        url: String,
        /// Additional request headers (`Name: value`).
        headers: Vec<String>,
    },
}

impl McpTransport {
    /// Values that may carry credentials: environment entries or headers.
    pub fn credentials_mut(&mut self) -> &mut Vec<String> {
        match self {
            Self::Stdio { env, .. } => env,
            Self::Http { headers, .. } => headers,
        }
    }

    /// Validates transport fields.
    pub fn validate(&self) -> Result<(), McpError> {
        match self {
            Self::Stdio { command, args: _, env: _ } => {
                if command.trim().is_empty() {
                    return Err(McpError::InvalidTransport("stdio command is empty".into()));
                }
            }
            Self::Http { url, headers: _ } => {
                if url.trim().is_empty() {
                    return Err(McpError::InvalidTransport("http url is empty".into()));
                }
            }
        }
        Ok(())
    }
}
