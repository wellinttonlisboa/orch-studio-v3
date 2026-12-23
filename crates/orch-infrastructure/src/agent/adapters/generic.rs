use std::sync::Arc;

use async_trait::async_trait;
use orch_application::agent::ports::AgentProvider;
use orch_application::shared::ports::PortError;
use orch_domain::{AgentCapabilities, AgentKind, AgentKindSlug, DetectedAgent};

use crate::agent::detection_services::DetectionServices;
use crate::agent::detector::detect_binary;

pub struct GenericAdapter {
    kind: AgentKind,
    services: Arc<DetectionServices>,
}

impl GenericAdapter {
    #[must_use]
    pub fn new(services: Arc<DetectionServices>) -> Self {
        Self {
            kind: AgentKind::new(
                AgentKindSlug::new("generic").expect("slug"),
                "Generic Agent",
                100,
            )
            .expect("kind"),
            services,
        }
    }
}

#[async_trait]
impl AgentProvider for GenericAdapter {
    fn kind(&self) -> &AgentKind {
        &self.kind
    }

    fn declared_capabilities(&self) -> AgentCapabilities {
        AgentCapabilities::generic_fallback()
    }

    async fn detect(&self) -> Result<DetectedAgent, PortError> {
        let probed_at = self.services.clock.now_rfc3339();
        let probe = detect_binary(
            &self.services,
            self.kind.slug(),
            &["orch-generic-agent"],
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
