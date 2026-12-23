//! Application use cases (single-responsibility orchestrators).

use chrono::Utc;
use orch_domain::AgentKind;

use crate::dto::{DetectedAgentDto, HealthStatusDto, ProjectDto, SystemHealthDto};
use crate::ports::{AgentRegistry, PortError, ProjectRepository};

/// Workspace semantic version surfaced to clients.
pub const APPLICATION_VERSION: &str = "3.0.0-alpha.0";

/// Returns backend health metadata.
pub struct GetSystemHealth;

impl GetSystemHealth {
    /// Executes the use case.
    #[must_use]
    pub fn execute() -> SystemHealthDto {
        SystemHealthDto {
            version: APPLICATION_VERSION.to_owned(),
            status: HealthStatusDto::Ok,
            checked_at: Utc::now().to_rfc3339(),
        }
    }
}

/// Probes registered agent providers and returns detection DTOs.
pub struct DetectInstalledAgents<'a, R: AgentRegistry + ?Sized> {
    registry: &'a R,
}

impl<'a, R: AgentRegistry + ?Sized> DetectInstalledAgents<'a, R> {
    /// Creates the use case with an agent registry port.
    #[must_use]
    pub const fn new(registry: &'a R) -> Self {
        Self { registry }
    }

    /// Detects each known agent kind in stable order.
    pub async fn execute(&self) -> Result<Vec<DetectedAgentDto>, PortError> {
        let mut results = Vec::with_capacity(self.registry.providers().len());
        for provider in self.registry.providers() {
            let detected = provider.detect().await?;
            results.push(detected);
        }
        sort_agents(&mut results);
        Ok(results)
    }
}

/// Lists registered projects from the repository port.
pub struct ListProjects<'a, P: ProjectRepository + ?Sized> {
    repository: &'a P,
}

impl<'a, P: ProjectRepository + ?Sized> ListProjects<'a, P> {
    /// Creates the use case with a project repository port.
    #[must_use]
    pub const fn new(repository: &'a P) -> Self {
        Self { repository }
    }

    /// Returns project summaries.
    pub async fn execute(&self) -> Result<Vec<ProjectDto>, PortError> {
        self.repository.list_projects().await
    }
}

fn sort_agents(agents: &mut [DetectedAgentDto]) {
    agents.sort_by(|a, b| {
        kind_rank(&a.kind).cmp(&kind_rank(&b.kind)).then_with(|| a.kind.cmp(&b.kind))
    });
}

fn kind_rank(kind: &str) -> u8 {
    match kind {
        k if k == AgentKind::ClaudeCode.as_str() => 0,
        k if k == AgentKind::CodexCli.as_str() => 1,
        k if k == AgentKind::CursorCli.as_str() => 2,
        k if k == AgentKind::OpenCode.as_str() => 3,
        k if k == AgentKind::GeminiCli.as_str() => 4,
        k if k == AgentKind::Kiro.as_str() => 5,
        k if k == AgentKind::Generic.as_str() => 6,
        _ => 99,
    }
}

#[cfg(test)]
mod tests {
    use orch_domain::AgentCapabilities;

    use super::*;
    use crate::dto::AgentCapabilitiesDto;
    use crate::ports::AgentProvider;
    use async_trait::async_trait;

    struct StaticAgent {
        kind: AgentKind,
        dto: DetectedAgentDto,
    }

    #[async_trait]
    impl AgentProvider for StaticAgent {
        fn kind(&self) -> AgentKind {
            self.kind
        }

        fn declared_capabilities(&self) -> AgentCapabilities {
            AgentCapabilities::HEADLESS
        }

        async fn detect(&self) -> Result<DetectedAgentDto, PortError> {
            Ok(self.dto.clone())
        }
    }

    struct TestRegistry {
        items: Vec<Box<dyn AgentProvider>>,
    }

    impl AgentRegistry for TestRegistry {
        fn providers(&self) -> &[Box<dyn AgentProvider>] {
            &self.items
        }
    }

    struct EmptyRepo;

    #[async_trait]
    impl ProjectRepository for EmptyRepo {
        async fn list_projects(&self) -> Result<Vec<ProjectDto>, PortError> {
            Ok(vec![])
        }
    }

    #[tokio::test]
    async fn list_projects_empty() {
        let repo = EmptyRepo;
        let list = ListProjects::new(&repo);
        let projects = list.execute().await.expect("ok");
        assert_eq!(projects.len(), 0);
    }

    #[test]
    fn system_health_version() {
        let health = GetSystemHealth::execute();
        assert_eq!(health.version, APPLICATION_VERSION);
        assert_eq!(health.status, HealthStatusDto::Ok);
    }

    #[tokio::test]
    async fn detect_sorts_by_kind() {
        let caps = AgentCapabilitiesDto::from(AgentCapabilities::HEADLESS);
        let registry = TestRegistry {
            items: vec![
                Box::new(StaticAgent {
                    kind: AgentKind::Generic,
                    dto: DetectedAgentDto {
                        kind: AgentKind::Generic.as_str().to_owned(),
                        display_name: AgentKind::Generic.display_name().to_owned(),
                        executable_path: None,
                        version: None,
                        installed: false,
                        capabilities: caps.clone(),
                    },
                }),
                Box::new(StaticAgent {
                    kind: AgentKind::ClaudeCode,
                    dto: DetectedAgentDto {
                        kind: AgentKind::ClaudeCode.as_str().to_owned(),
                        display_name: AgentKind::ClaudeCode.display_name().to_owned(),
                        executable_path: Some("/usr/bin/claude".to_owned()),
                        version: Some("1.0".to_owned()),
                        installed: true,
                        capabilities: caps,
                    },
                }),
            ],
        };
        let uc = DetectInstalledAgents::new(&registry);
        let out = uc.execute().await.expect("ok");
        assert_eq!(out.first().map(|a| a.kind.as_str()), Some("claude_code"));
    }
}
