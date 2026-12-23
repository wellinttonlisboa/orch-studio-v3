use async_trait::async_trait;
use orch_application::agent::ports::AgentProvider;
use orch_application::shared::ports::PortError;
use orch_domain::{AgentCapabilities, AgentKind, AgentKindSlug, DetectedAgent};

use crate::agent::detector::detect_binary;

pub struct GenericAdapter {
    kind: AgentKind,
}

impl Default for GenericAdapter {
    fn default() -> Self {
        Self {
            kind: AgentKind::new(
                AgentKindSlug::new("generic").expect("slug"),
                "Generic Fallback",
                1000,
            )
            .expect("kind"),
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
        let probe = detect_binary(&["orch-generic-agent"]).await?;
        Ok(DetectedAgent::new(
            self.kind.clone(),
            probe.installed,
            probe.executable_path.map(|p| p.display().to_string()),
            probe.version_label,
            self.declared_capabilities(),
        ))
    }
}
