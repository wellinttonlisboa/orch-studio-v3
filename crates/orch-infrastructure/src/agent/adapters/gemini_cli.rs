use async_trait::async_trait;
use orch_application::agent::ports::AgentProvider;
use orch_application::shared::ports::PortError;
use orch_domain::{AgentCapabilities, AgentKind, AgentKindSlug, DetectedAgent};

use crate::agent::detector::detect_binary;

pub struct GeminiCliAdapter {
    kind: AgentKind,
}

impl Default for GeminiCliAdapter {
    fn default() -> Self {
        Self {
            kind: AgentKind::new(AgentKindSlug::new("gemini_cli").expect("slug"), "Gemini CLI", 50)
                .expect("kind"),
        }
    }
}

#[async_trait]
impl AgentProvider for GeminiCliAdapter {
    fn kind(&self) -> &AgentKind {
        &self.kind
    }

    fn declared_capabilities(&self) -> AgentCapabilities {
        AgentCapabilities::TOKEN_STREAM | AgentCapabilities::HEADLESS | AgentCapabilities::MCP
    }

    async fn detect(&self) -> Result<DetectedAgent, PortError> {
        let probe = detect_binary(&["gemini"]).await?;
        Ok(DetectedAgent::new(
            self.kind.clone(),
            probe.installed,
            probe.executable_path.map(|p| p.display().to_string()),
            probe.version_label,
            self.declared_capabilities(),
        ))
    }
}
