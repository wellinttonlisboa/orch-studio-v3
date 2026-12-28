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

pub struct CodexCliAdapter {
    kind: AgentKind,
    services: Arc<DetectionServices>,
}

impl CodexCliAdapter {
    #[must_use]
    pub fn new(services: Arc<DetectionServices>) -> Self {
        Self {
            kind: AgentKind::new(AgentKindSlug::new("codex_cli").expect("slug"), "Codex CLI", 20)
                .expect("kind"),
            services,
        }
    }
}

#[async_trait]
impl AgentProvider for CodexCliAdapter {
    fn kind(&self) -> &AgentKind {
        &self.kind
    }

    fn declared_capabilities(&self) -> AgentCapabilities {
        AgentCapabilities::TOKEN_STREAM
            | AgentCapabilities::IMAGES
            | AgentCapabilities::HEADLESS
            | AgentCapabilities::MCP
    }

    fn distribution(&self) -> Option<AgentDistribution> {
        let package = "@openai/codex";
        Some(AgentDistribution {
            npm_package: Some(package),
            updater: Some(OwnUpdater {
                args: &["update"],
                places: &["/packages/standalone/"],
                latest: LatestVersionSource::Npm(package),
            }),
            by_hand: Some("codex update"),
        })
    }

    async fn detect(&self) -> Result<DetectedAgent, PortError> {
        let probed_at = self.services.clock.now_rfc3339();
        let probe = detect_binary(
            &self.services,
            self.kind.slug(),
            &["codex"],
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
