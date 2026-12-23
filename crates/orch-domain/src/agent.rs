//! Agent kinds and capability flags.

use bitflags::bitflags;

/// Well-known coding agent CLIs Orch can orchestrate.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum AgentKind {
    /// Anthropic Claude Code.
    ClaudeCode,
    /// OpenAI Codex CLI.
    CodexCli,
    /// Cursor CLI / agent.
    CursorCli,
    /// OpenCode.
    OpenCode,
    /// Google Gemini CLI.
    GeminiCli,
    /// Amazon Kiro.
    Kiro,
    /// Unknown or custom CLI (fallback adapter).
    Generic,
}

impl AgentKind {
    /// Stable snake-case identifier for persistence and APIs.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::ClaudeCode => "claude_code",
            Self::CodexCli => "codex_cli",
            Self::CursorCli => "cursor_cli",
            Self::OpenCode => "open_code",
            Self::GeminiCli => "gemini_cli",
            Self::Kiro => "kiro",
            Self::Generic => "generic",
        }
    }

    /// Human-readable label for UI surfaces.
    #[must_use]
    pub const fn display_name(self) -> &'static str {
        match self {
            Self::ClaudeCode => "Claude Code",
            Self::CodexCli => "Codex CLI",
            Self::CursorCli => "Cursor CLI",
            Self::OpenCode => "OpenCode",
            Self::GeminiCli => "Gemini CLI",
            Self::Kiro => "Kiro",
            Self::Generic => "Generic Fallback",
        }
    }
}

bitflags! {
    /// Capability flags advertised by an installed agent CLI.
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
    pub struct AgentCapabilities: u32 {
        /// Supports lifecycle hooks (pre/post tool, etc.).
        const HOOKS = 1 << 0;
        /// Streams tokens / partial output.
        const TOKEN_STREAM = 1 << 1;
        /// Can attach to or spawn terminal sessions.
        const TERMINAL = 1 << 2;
        /// Syncs rules / instructions from the workspace.
        const RULE_SYNC = 1 << 3;
        /// MCP or tool bridge integration.
        const MCP = 1 << 4;
        /// Headless / CI-friendly non-interactive mode.
        const HEADLESS = 1 << 5;
    }
}

impl AgentCapabilities {
    /// Capabilities Orch assumes for the generic fallback adapter.
    #[must_use]
    pub const fn generic_fallback() -> Self {
        Self::HEADLESS
    }

    /// Iterates set capability flags as stable string tokens (for APIs and UI).
    pub fn iter_labels(self) -> impl Iterator<Item = &'static str> {
        let flags = self;
        [
            (Self::HOOKS, "hooks"),
            (Self::TOKEN_STREAM, "token_stream"),
            (Self::TERMINAL, "terminal"),
            (Self::RULE_SYNC, "rule_sync"),
            (Self::MCP, "mcp"),
            (Self::HEADLESS, "headless"),
        ]
        .into_iter()
        .filter(move |(flag, _)| flags.contains(*flag))
        .map(|(_, label)| label)
    }
}

#[cfg(test)]
mod tests {
    use super::{AgentCapabilities, AgentKind};

    #[test]
    fn agent_kind_roundtrip_str() {
        assert_eq!(AgentKind::ClaudeCode.as_str(), "claude_code");
        assert_eq!(AgentKind::ClaudeCode.display_name(), "Claude Code");
    }

    #[test]
    fn capabilities_labels_match_flags() {
        let caps = AgentCapabilities::HOOKS | AgentCapabilities::TOKEN_STREAM;
        let labels: Vec<_> = caps.iter_labels().collect();
        assert_eq!(labels, vec!["hooks", "token_stream"]);
    }
}
