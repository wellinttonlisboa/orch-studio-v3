//! [`McpToolSummary`] from `tools/list`.

use super::error::McpError;
use super::mcp_tool_access::McpToolAccess;

/// Longest tool name of the MCP specification.
const MAX_NAME: usize = 128;

/// One tool a server offers.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct McpToolSummary {
    name: String,
    description: Option<String>,
    access: McpToolAccess,
}

impl McpToolSummary {
    /// Accepts the names the MCP specification allows. Names end up in the permission lists of
    /// provider CLIs, where a comma or a space would grant something else.
    pub fn new(
        name: impl Into<String>,
        description: Option<String>,
        access: McpToolAccess,
    ) -> Result<Self, McpError> {
        let name = name.into();
        let allowed = |ch: char| ch.is_ascii_alphanumeric() || matches!(ch, '_' | '-' | '.');
        if name.is_empty() || name.len() > MAX_NAME || !name.chars().all(allowed) {
            return Err(McpError::InvalidToolName(name));
        }
        Ok(Self { name, description, access })
    }

    /// Tool name as reported by the server.
    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Whether it only reads.
    #[must_use]
    pub const fn access(&self) -> McpToolAccess {
        self.access
    }

    /// What the server says about it.
    #[must_use]
    pub fn description(&self) -> Option<&str> {
        self.description.as_deref()
    }
}

#[cfg(test)]
mod tests {
    use super::McpToolSummary;
    use crate::McpToolAccess;

    #[test]
    fn a_name_cannot_smuggle_another_permission() {
        let accepted = |name: &str| McpToolSummary::new(name, None, McpToolAccess::Read).is_ok();
        assert!(accepted("jira.get-issue_2"));
        for name in ["", "get,Bash", "get Bash", "get(*)", "*", &"a".repeat(129)] {
            assert!(!accepted(name), "{name}");
        }
    }
}
