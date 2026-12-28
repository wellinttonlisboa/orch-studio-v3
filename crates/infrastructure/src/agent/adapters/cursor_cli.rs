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

pub struct CursorCliAdapter {
    kind: AgentKind,
    services: Arc<DetectionServices>,
}

impl CursorCliAdapter {
    #[must_use]
    pub fn new(services: Arc<DetectionServices>) -> Self {
        Self {
            kind: AgentKind::new(AgentKindSlug::new("cursor_cli").expect("slug"), "Grok Build", 30)
                .expect("kind"),
            services,
        }
    }
}

#[async_trait]
impl AgentProvider for CursorCliAdapter {
    fn kind(&self) -> &AgentKind {
        &self.kind
    }

    fn declared_capabilities(&self) -> AgentCapabilities {
        AgentCapabilities::TOKEN_STREAM
            | AgentCapabilities::TERMINAL
            | AgentCapabilities::RULE_SYNC
            | AgentCapabilities::MCP
            | AgentCapabilities::HEADLESS
    }

    fn distribution(&self) -> Option<AgentDistribution> {
        Some(AgentDistribution {
            npm_package: None,
            updater: Some(OwnUpdater {
                args: &["update"],
                places: &["/cursor-agent/versions/"],
                latest: LatestVersionSource::Program {
                    args: &["about", "--format", "json"],
                    field: "latestVersion",
                },
            }),
            by_hand: Some("cursor-agent update"),
        })
    }

    async fn detect(&self) -> Result<DetectedAgent, PortError> {
        let probed_at = self.services.clock.now_rfc3339();
        let probe = detect_binary(
            &self.services,
            self.kind.slug(),
            &["cursor-agent", "agent"],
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
