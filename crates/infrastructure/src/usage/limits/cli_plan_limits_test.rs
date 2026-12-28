use std::os::unix::fs::PermissionsExt;
use std::path::Path;
use std::sync::Arc;

use application::agent::ports::InstalledAgentsStore;
use application::shared::ports::PortError;
use application::usage::ports::PlanLimitsReader;
use async_trait::async_trait;
use domain::{
    AgentCapabilities, AgentCapabilityProfile, AgentKind, AgentKindSlug, CapabilitySource,
    DetectedAgent, InstalledAgentsSnapshot, LimitWindowKind, PlanLimitsState,
};

use super::CliPlanLimits;
use crate::system::SystemClock;

struct Installed(Vec<DetectedAgent>);

#[async_trait]
impl InstalledAgentsStore for Installed {
    async fn list_installed(&self) -> Result<InstalledAgentsSnapshot, PortError> {
        Ok(InstalledAgentsSnapshot::new(String::new(), self.0.clone()))
    }
    async fn rescan_installed(&self) -> Result<InstalledAgentsSnapshot, PortError> {
        self.list_installed().await
    }
}

fn agent(slug: &str, dir: &Path, script: &str) -> DetectedAgent {
    let kind = AgentKind::new(AgentKindSlug::new(slug).expect("slug"), slug, 1).expect("kind");
    let path = dir.join(slug);
    std::fs::write(&path, format!("#!/bin/sh\necho x >> {0}.times\n{script}", path.display()))
        .expect("script");
    std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755)).expect("mode");
    let profile = AgentCapabilityProfile::new(
        AgentCapabilities::HEADLESS,
        CapabilitySource::DeclaredFallback,
        None,
    );
    DetectedAgent::new(kind, true, Some(path.display().to_string()), None, profile)
}

const CLAUDE: &str = r#"read -r line; echo '{"type":"system"}'
echo '{"type":"control_response","response":{"request_id":"initialize","response":{"account":{"tokenSource":"claude.ai"}}}}'
read -r line
echo '{"type":"control_response","response":{"request_id":"get_usage","response":{"subscription_type":"max","rate_limits_available":true,"rate_limits":{"seven_day":{"utilization":71}}}}}'
"#;
const CODEX: &str = r#"read -r line; echo '{"id":1,"result":{}}'; read -r line; read -r line
echo '{"id":2,"result":{"account":null,"requiresOpenaiAuth":true}}'; read -r line
"#;

#[tokio::test]
async fn each_cli_tells_its_own_limits_and_a_recent_answer_is_enough() {
    let dir = tempfile::tempdir().expect("temp");
    let agents = vec![
        agent("claude_code", dir.path(), CLAUDE),
        agent("codex_cli", dir.path(), CODEX),
        agent("gemini_cli", dir.path(), ""),
    ];
    let limits = CliPlanLimits::new(Arc::new(Installed(agents)), None, Arc::new(SystemClock));
    let told = limits.read(false).await.expect("limits");
    let [claude, codex, gemini] = &told[..] else { panic!("three: {told:?}") };
    let PlanLimitsState::Known(windows) = &claude.state else { panic!("{claude:?}") };
    assert_eq!((claude.plan.as_deref(), &windows[0].kind), (Some("max"), &LimitWindowKind::Week));
    assert_eq!(codex.state, PlanLimitsState::SignedOut);
    assert_eq!(gemini.state, PlanLimitsState::NotTold);

    let times = || {
        let path = dir.path().join("claude_code.times");
        std::fs::read_to_string(path).expect("times").lines().count()
    };
    assert_eq!(limits.read(false).await.expect("again"), told);
    assert_eq!(times(), 1);
    limits.read(true).await.expect("fresh");
    assert_eq!(times(), 2);
}

#[tokio::test]
async fn one_that_does_not_answer_does_not_hide_the_others() {
    let dir = tempfile::tempdir().expect("temp");
    let agents =
        vec![agent("claude_code", dir.path(), "exit 1"), agent("codex_cli", dir.path(), CODEX)];
    let limits = CliPlanLimits::new(Arc::new(Installed(agents)), None, Arc::new(SystemClock));
    let told = limits.read(false).await.expect("limits");
    assert_eq!(told[0].state, PlanLimitsState::Failed);
    assert_eq!(told[1].state, PlanLimitsState::SignedOut);
}
