//! [`McpToolPolicy`].

use super::mcp_tool_access::McpToolAccess;
use super::mcp_tool_summary::McpToolSummary;

/// Which tools of a server the agents may call. Reading is allowed and writing is not, until a
/// person changes one tool.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct McpToolPolicy {
    allowed_writes: Vec<String>,
    refused_reads: Vec<String>,
}

impl McpToolPolicy {
    /// Rehydrates the exceptions a person made.
    #[must_use]
    pub const fn new(allowed_writes: Vec<String>, refused_reads: Vec<String>) -> Self {
        Self { allowed_writes, refused_reads }
    }

    /// Writing tools turned on.
    #[must_use]
    pub fn allowed_writes(&self) -> &[String] {
        &self.allowed_writes
    }

    /// Reading tools turned off.
    #[must_use]
    pub fn refused_reads(&self) -> &[String] {
        &self.refused_reads
    }

    /// Whether the agents may call `tool`. A tool that used to read and now writes is refused
    /// again, because turning it on was never asked for.
    #[must_use]
    pub fn allows(&self, tool: &McpToolSummary) -> bool {
        let named = |names: &[String]| names.iter().any(|name| name == tool.name());
        match tool.access() {
            McpToolAccess::Read => !named(&self.refused_reads),
            McpToolAccess::Write => named(&self.allowed_writes),
        }
    }

    /// Turns one tool on or off.
    pub fn set(&mut self, tool: &McpToolSummary, allowed: bool) {
        self.allowed_writes.retain(|name| name != tool.name());
        self.refused_reads.retain(|name| name != tool.name());
        match (tool.access(), allowed) {
            (McpToolAccess::Write, true) => self.allowed_writes.push(tool.name().to_owned()),
            (McpToolAccess::Read, false) => self.refused_reads.push(tool.name().to_owned()),
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::McpToolPolicy;
    use crate::{McpToolAccess, McpToolSummary};

    fn tool(name: &str, access: McpToolAccess) -> McpToolSummary {
        McpToolSummary::new(name, None, access).expect("tool")
    }

    #[test]
    fn reading_is_on_and_writing_is_off_until_changed() {
        let (get, create) =
            (tool("get", McpToolAccess::Read), tool("create", McpToolAccess::Write));
        let mut policy = McpToolPolicy::default();
        assert!(policy.allows(&get));
        assert!(!policy.allows(&create));
        policy.set(&get, false);
        policy.set(&create, true);
        assert!(!policy.allows(&get));
        assert!(policy.allows(&create));
        policy.set(&get, true);
        policy.set(&create, false);
        assert_eq!(policy, McpToolPolicy::default());
    }

    #[test]
    fn a_tool_that_starts_writing_is_refused_again() {
        let mut policy = McpToolPolicy::default();
        policy.set(&tool("sync", McpToolAccess::Read), true);
        assert!(!policy.allows(&tool("sync", McpToolAccess::Write)));
    }
}
