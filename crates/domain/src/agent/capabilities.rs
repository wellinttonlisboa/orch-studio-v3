//! [`AgentCapabilities`] flags.

use bitflags::bitflags;

bitflags! {
    /// Capability flags advertised by an agent CLI adapter.
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
    pub struct AgentCapabilities: u32 {
        /// Lifecycle hooks.
        const HOOKS = 1 << 0;
        /// Streaming output.
        const TOKEN_STREAM = 1 << 1;
        /// Terminal integration.
        const TERMINAL = 1 << 2;
        /// Workspace rule sync.
        const RULE_SYNC = 1 << 3;
        /// MCP / tool bridge.
        const MCP = 1 << 4;
        /// Headless / CI mode.
        const HEADLESS = 1 << 5;
        /// Pictures with the prompt.
        const IMAGES = 1 << 6;
    }
}

impl AgentCapabilities {
    /// Default for the generic fallback adapter.
    #[must_use]
    pub const fn generic_fallback() -> Self {
        Self::HEADLESS
    }

    /// Active capability tokens (for edge mappers).
    pub fn tokens(self) -> impl Iterator<Item = &'static str> {
        [
            (Self::HOOKS, "hooks"),
            (Self::TOKEN_STREAM, "token_stream"),
            (Self::TERMINAL, "terminal"),
            (Self::RULE_SYNC, "rule_sync"),
            (Self::MCP, "mcp"),
            (Self::HEADLESS, "headless"),
            (Self::IMAGES, "images"),
        ]
        .into_iter()
        .filter(move |(f, _)| self.contains(*f))
        .map(|(_, t)| t)
    }
}

#[cfg(test)]
mod tests {
    use super::AgentCapabilities;

    #[test]
    fn tokens_reflect_flags() {
        let caps = AgentCapabilities::HOOKS | AgentCapabilities::MCP;
        let list: Vec<_> = caps.tokens().collect();
        assert_eq!(list, vec!["hooks", "mcp"]);
    }
}
