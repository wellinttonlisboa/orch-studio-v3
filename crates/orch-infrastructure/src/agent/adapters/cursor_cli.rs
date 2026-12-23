use std::sync::Arc;

use async_trait::async_trait;
use orch_application::agent::ports::AgentProvider;
use orch_application::shared::ports::PortError;
use orch_domain::{AgentCapabilities, AgentKind, AgentKindSlug, DetectedAgent};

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
            kind: AgentKind::new(AgentKindSlug::new("cursor_cli").expect("slug"), "Cursor CLI", 30)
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
