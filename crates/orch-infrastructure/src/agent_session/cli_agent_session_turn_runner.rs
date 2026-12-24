//! CLI-backed [`AgentSessionTurnRunner`].

use std::collections::HashMap;
use std::process::Stdio;
use std::sync::Arc;

use orch_application::agent::ports::AgentRegistry;
use orch_application::agent_session::ports::AgentSessionTurnRunner;
use orch_application::shared::ports::PortError;
use orch_domain::{AgentSessionId, ProjectPath};
use tokio::process::Command;
use tokio::sync::Mutex;

type StopMap = Arc<Mutex<HashMap<String, bool>>>;

pub struct CliAgentSessionTurnRunner {
    agents: Arc<dyn AgentRegistry>,
    stop_flags: StopMap,
    test_program: Option<String>,
}

impl CliAgentSessionTurnRunner {
    #[must_use]
    pub fn new(agents: Arc<dyn AgentRegistry>) -> Self {
        Self { agents, stop_flags: Arc::new(Mutex::new(HashMap::new())), test_program: None }
    }

    #[must_use]
    pub fn with_test_program(agents: Arc<dyn AgentRegistry>, program: impl Into<String>) -> Self {
        Self {
            agents,
            stop_flags: Arc::new(Mutex::new(HashMap::new())),
            test_program: Some(program.into()),
        }
    }
}

async fn resolve_executable(
    agents: &dyn AgentRegistry,
    provider_slug: &str,
) -> Result<String, PortError> {
    let provider = agents
        .providers()
        .iter()
        .find(|p| p.kind().slug().as_str() == provider_slug)
        .ok_or_else(|| PortError::Validation(format!("unknown provider: {provider_slug}")))?;
    let detected = provider.detect().await?;
    detected
        .executable_path()
        .map(str::to_owned)
        .ok_or_else(|| PortError::Agent(format!("agent not installed: {provider_slug}")))
}

#[async_trait::async_trait]
impl AgentSessionTurnRunner for CliAgentSessionTurnRunner {
    async fn stop_turn(&self, session_id: &AgentSessionId) {
        let mut map = self.stop_flags.lock().await;
        map.insert(session_id.as_str().to_owned(), true);
    }

    async fn run_turn(
        &self,
        session_id: &AgentSessionId,
        project_path: &ProjectPath,
        provider_slug: &str,
        prompt: &str,
    ) -> Result<String, PortError> {
        self.stop_flags.lock().await.insert(session_id.as_str().to_owned(), false);

        let program = if let Some(test_program) = &self.test_program {
            test_program.clone()
        } else {
            resolve_executable(self.agents.as_ref(), provider_slug).await?
        };

        let mut command = Command::new(&program);
        command.current_dir(project_path.as_str());
        command.arg(prompt);
        command.stdin(Stdio::null());
        command.stdout(Stdio::piped());
        command.stderr(Stdio::piped());
        command.kill_on_drop(true);

        let child = command
            .spawn()
            .map_err(|e| PortError::Agent(format!("failed to spawn {program}: {e}")))?;

        let output = child
            .wait_with_output()
            .await
            .map_err(|e| PortError::Agent(format!("wait {program}: {e}")))?;

        let stopped =
            self.stop_flags.lock().await.get(session_id.as_str()).copied().unwrap_or(false);
        self.stop_flags.lock().await.remove(session_id.as_str());
        if stopped {
            return Err(PortError::Agent("session turn stopped".to_owned()));
        }

        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            return Err(PortError::Agent(format!("agent exited: {stderr}")));
        }
        let stdout = String::from_utf8_lossy(&output.stdout).trim().to_owned();
        if stdout.is_empty() {
            return Err(PortError::Agent("empty agent response".to_owned()));
        }
        Ok(stdout)
    }
}
