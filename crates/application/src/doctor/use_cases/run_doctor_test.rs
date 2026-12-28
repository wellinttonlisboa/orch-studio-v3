//! Run doctor handler tests.

#[cfg(test)]
mod tests {
    use async_trait::async_trait;
    use domain::{
        AgentCapabilities, AgentCapabilityProfile, AgentKind, AgentKindSlug, CheckCategory,
        CheckSeverity, DetectedAgent,
    };

    use crate::agent::ports::{
        AgentHookInstaller, AgentProvider, AgentRegistry, AgentRuleSynchronizer,
    };
    use crate::doctor::ports::{EnvironmentProbe, GitProbeResult};
    use crate::doctor::use_cases::run_doctor::{RunDoctorHandler, RunDoctorQuery};
    use crate::shared::ports::{Clock, PortError};

    struct StubEnvironment;

    #[async_trait]
    impl EnvironmentProbe for StubEnvironment {
        async fn probe_git(&self) -> Result<GitProbeResult, PortError> {
            Ok(GitProbeResult { available: true, executable_path: Some("/usr/bin/git".to_owned()) })
        }

        async fn probe_temp_writable(&self) -> Result<bool, PortError> {
            Ok(true)
        }

        fn host_os(&self) -> &'static str {
            "test"
        }

        fn host_arch(&self) -> &'static str {
            "test"
        }
    }

    struct StubClock;

    impl Clock for StubClock {
        fn unix_millis(&self) -> u64 {
            0
        }

        fn now_rfc3339(&self) -> String {
            "1970-01-01T00:00:00Z".to_owned()
        }
    }

    struct StubProvider {
        detected: DetectedAgent,
    }

    impl StubProvider {
        fn new(detected: DetectedAgent) -> Self {
            Self { detected }
        }
    }

    #[async_trait]
    impl AgentProvider for StubProvider {
        fn kind(&self) -> &AgentKind {
            self.detected.kind()
        }

        fn declared_capabilities(&self) -> AgentCapabilities {
            AgentCapabilities::HEADLESS
        }

        async fn detect(&self) -> Result<DetectedAgent, PortError> {
            Ok(self.detected.clone())
        }
    }

    struct StubRegistry {
        providers: Vec<Box<dyn AgentProvider>>,
    }

    impl StubRegistry {
        fn new(providers: Vec<Box<dyn AgentProvider>>) -> Self {
            Self { providers }
        }
    }

    impl AgentRegistry for StubRegistry {
        fn providers(&self) -> &[Box<dyn AgentProvider>] {
            &self.providers
        }

        fn rule_synchronizers(&self) -> &[Box<dyn AgentRuleSynchronizer>] {
            &[]
        }

        fn hook_installers(&self) -> &[Box<dyn AgentHookInstaller>] {
            &[]
        }
    }

    fn claude_detected(
        installed: bool,
        path: Option<&str>,
        version: Option<&str>,
    ) -> DetectedAgent {
        let kind =
            AgentKind::new(AgentKindSlug::new("claude_code").expect("slug"), "Claude Code", 10)
                .expect("kind");
        DetectedAgent::new(
            kind,
            installed,
            path.map(str::to_owned),
            version.map(str::to_owned),
            AgentCapabilityProfile::declared_fallback(AgentCapabilities::HEADLESS),
        )
    }

    #[tokio::test]
    async fn installed_agent_check_includes_display_name_and_subtitle() {
        let detected = claude_detected(true, Some("/usr/local/bin/claude"), Some("1.2.3"));
        let registry = StubRegistry::new(vec![Box::new(StubProvider::new(detected))]);
        let handler = RunDoctorHandler::new(
            &StubEnvironment,
            &registry,
            &StubClock,
            None,
            &UnusedWorkspaceInspector,
            None,
            None,
        );

        let out = handler.handle(RunDoctorQuery { project_id: None }).await.expect("doctor");
        let agent_checks: Vec<_> =
            out.report.checks().iter().filter(|c| c.category() == CheckCategory::Agents).collect();
        assert_eq!(agent_checks.len(), 1);
        let check = agent_checks[0];
        assert_eq!(check.severity(), CheckSeverity::Pass);
        assert_eq!(check.title_key(), "doctor.agent_installed.title");
        assert_eq!(check.detail(), Some("Claude Code"));
        assert_eq!(check.subtitle(), Some("1.2.3 · /usr/local/bin/claude"));
    }

    #[tokio::test]
    async fn installed_agent_without_probe_metadata_omits_subtitle() {
        let detected = claude_detected(true, None, None);
        let registry = StubRegistry::new(vec![Box::new(StubProvider::new(detected))]);
        let handler = RunDoctorHandler::new(
            &StubEnvironment,
            &registry,
            &StubClock,
            None,
            &UnusedWorkspaceInspector,
            None,
            None,
        );

        let out = handler.handle(RunDoctorQuery { project_id: None }).await.expect("doctor");
        let check = out
            .report
            .checks()
            .iter()
            .find(|c| c.id().as_str() == "agent_claude_code")
            .expect("agent check");
        assert_eq!(check.detail(), Some("Claude Code"));
        assert_eq!(check.subtitle(), None);
    }

    struct UnusedWorkspaceInspector;

    #[async_trait]
    impl crate::project::ports::WorkspaceInspector for UnusedWorkspaceInspector {
        async fn analyze(&self, _path: &str) -> Result<domain::ProjectAnalysis, PortError> {
            Err(PortError::Io("workspace inspector not used in this test".to_owned()))
        }

        async fn detect_stacks(&self, _: &str) -> Result<Vec<domain::DetectedStack>, PortError> {
            Err(PortError::Io("workspace inspector not used in this test".to_owned()))
        }

        async fn is_writable(&self, _path: &str) -> Result<bool, PortError> {
            Err(PortError::Io("workspace inspector not used in this test".to_owned()))
        }
    }
}
