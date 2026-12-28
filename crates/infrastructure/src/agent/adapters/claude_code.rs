//! Claude Code adapter.

use std::sync::Arc;

use application::agent::ports::AgentProvider;
use application::shared::ports::PortError;
use async_trait::async_trait;
use domain::{
    AgentCapabilities, AgentDistribution, AgentKind, AgentKindSlug, DetectedAgent,
    LatestVersionSource, OwnUpdater,
};

use crate::agent::detection_services::DetectionServices;
use crate::agent::detector::detect_binary;

/// Claude Code CLI adapter.
pub struct ClaudeCodeAdapter {
    kind: AgentKind,
    services: Arc<DetectionServices>,
}

impl ClaudeCodeAdapter {
    /// Constructs the adapter with shared detection dependencies.
    #[must_use]
    pub fn new(services: Arc<DetectionServices>) -> Self {
        Self {
            kind: AgentKind::new(
                AgentKindSlug::new("claude_code").expect("slug"),
                "Claude Code",
                10,
            )
            .expect("kind"),
            services,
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
            | AgentCapabilities::IMAGES
            | AgentCapabilities::TERMINAL
            | AgentCapabilities::RULE_SYNC
            | AgentCapabilities::MCP
            | AgentCapabilities::HEADLESS
    }

    fn distribution(&self) -> Option<AgentDistribution> {
        Some(AgentDistribution {
            npm_package: Some("@anthropic-ai/claude-code"),
            updater: Some(OwnUpdater {
                args: &["update"],
                places: &["/.local/share/claude/", "/claude/versions/", "/.local/bin/claude.exe"],
                latest: LatestVersionSource::Page(
                    "https://downloads.claude.ai/claude-code-releases/latest",
                ),
            }),
            by_hand: Some("claude update"),
        })
    }

    async fn detect(&self) -> Result<DetectedAgent, PortError> {
        let probed_at = self.services.clock.now_rfc3339();
        let probe = detect_binary(
            &self.services,
            self.kind.slug(),
            &["claude", "claude-code"],
            self.declared_capabilities(),
            probed_at,
        )
        .await?;
        Ok(DetectedAgent::new(
            self.kind.clone(),
            probe.installed,
            probe.executable_path.map(|p| p.display().to_string()),
            probe.version_label,
            probe.capability_profile,
        ))
    }
}
