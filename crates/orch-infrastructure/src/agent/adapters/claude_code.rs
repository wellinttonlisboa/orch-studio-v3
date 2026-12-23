//! Claude Code adapter.

use async_trait::async_trait;
use orch_application::agent::ports::AgentProvider;
use orch_application::shared::ports::PortError;
use orch_domain::{AgentCapabilities, AgentKind, AgentKindSlug, DetectedAgent};

use crate::agent::detector::detect_binary;

/// Claude Code CLI adapter.
pub struct ClaudeCodeAdapter {
    kind: AgentKind,
}

impl Default for ClaudeCodeAdapter {
    fn default() -> Self {
        Self {
            kind: AgentKind::new(
                AgentKindSlug::new("claude_code").expect("slug"),
                "Claude Code",
                10,
            )
            .expect("kind"),
        }
    }
}

#[async_trait]
impl AgentProvider for ClaudeCodeAdapter {
    fn kind(&self) -> &AgentKind {
        &self.kind
    }

    fn declared_capabilities(&self) -> AgentCapabilities {
        AgentCapabilities::HOOKS
            | AgentCapabilities::TOKEN_STREAM
            | AgentCapabilities::TERMINAL
            | AgentCapabilities::RULE_SYNC
            | AgentCapabilities::MCP
            | AgentCapabilities::HEADLESS
    }

    async fn detect(&self) -> Result<DetectedAgent, PortError> {
        let probe = detect_binary(&["claude", "claude-code"]).await?;
        Ok(DetectedAgent::new(
            self.kind.clone(),
            probe.installed,
            probe.executable_path.map(|p| p.display().to_string()),
            probe.version_label,
            self.declared_capabilities(),
        ))
    }
}
