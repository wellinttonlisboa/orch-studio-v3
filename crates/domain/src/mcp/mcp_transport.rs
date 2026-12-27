//! [`McpTransport`] connection settings.

use super::error::McpError;

/// How Code Studio reaches an MCP server for probing and tooling.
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

    /// Names and values of the environment entries or headers.
    pub fn credentials(&self) -> impl Iterator<Item = (&str, &str)> {
        let (lines, separator) = match self {
            Self::Stdio { env, .. } => (env, '='),
            Self::Http { headers, .. } => (headers, ':'),
        };
        lines
            .iter()
            .filter_map(move |line| line.split_once(separator))
            .map(|(name, value)| (name.trim(), value.trim()))
    }

    /// Adds or replaces an environment entry or header.
    pub fn set_credential(&mut self, name: &str, value: &str) {
        let same = |line: &str, separator| {
            line.split_once(separator).is_some_and(|(own, _)| own.trim().eq_ignore_ascii_case(name))
        };
        match self {
            Self::Stdio { env, .. } => {
                env.retain(|line| !same(line, '='));
                env.push(format!("{name}={value}"));
            }
            Self::Http { headers, .. } => {
                headers.retain(|line| !same(line, ':'));
                headers.push(format!("{name}: {value}"));
            }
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
