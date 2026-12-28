use std::sync::Arc;

use application::agent::ports::AgentProvider;
use application::shared::ports::PortError;
use async_trait::async_trait;
use domain::{AgentCapabilities, AgentDistribution, AgentKind, AgentKindSlug, DetectedAgent};

use crate::agent::detection_services::DetectionServices;
use crate::agent::detector::detect_binary;

pub struct KiroAdapter {
    kind: AgentKind,
    services: Arc<DetectionServices>,
}

impl KiroAdapter {
    #[must_use]
    pub fn new(services: Arc<DetectionServices>) -> Self {
        Self {
            kind: AgentKind::new(AgentKindSlug::new("kiro").expect("slug"), "Kiro", 60)
                .expect("kind"),
            services,
        }
    }
}

#[async_trait]
impl AgentProvider for KiroAdapter {
    fn kind(&self) -> &AgentKind {
        &self.kind
    }

    fn declared_capabilities(&self) -> AgentCapabilities {
        AgentCapabilities::HOOKS
            | AgentCapabilities::TOKEN_STREAM
            | AgentCapabilities::TERMINAL
            | AgentCapabilities::HEADLESS
            | AgentCapabilities::RULE_SYNC
    }

    fn distribution(&self) -> Option<AgentDistribution> {
        Some(AgentDistribution {
            npm_package: None,
            updater: None,
            by_hand: Some("kiro-cli update"),
        })
    }

    async fn detect(&self) -> Result<DetectedAgent, PortError> {
        let probed_at = self.services.clock.now_rfc3339();
        let probe = detect_binary(
            &self.services,
            self.kind.slug(),
            &["kiro-cli", "kiro"],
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
