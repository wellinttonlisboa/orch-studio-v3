//! CLI-backed [`AgentSessionTurnRunner`].

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use application::agent::ports::AgentRegistry;
use application::agent_session::ports::{AgentSessionTurnOutcome, AgentSessionTurnRunner};
use application::shared::ports::PortError;
use domain::{AgentSessionId, AgentTask, ProjectPath};
use tokio::sync::{Mutex, oneshot};

use crate::agent::headless::{HeadlessClis, HeadlessInvocation};
use crate::agent::output::{AgentOutputReader, PlainTextReader, read_all};

type StopSenderMap = Arc<Mutex<HashMap<String, oneshot::Sender<()>>>>;

pub struct CliAgentSessionTurnRunner {
    agents: Arc<dyn AgentRegistry>,
    stop_senders: StopSenderMap,
    clis: HeadlessClis,
    test_program: Option<String>,
}

impl CliAgentSessionTurnRunner {
    #[must_use]
    pub fn new(agents: Arc<dyn AgentRegistry>, run_files_root: PathBuf) -> Self {
        Self {
            agents,
            stop_senders: Arc::new(Mutex::new(HashMap::new())),
            clis: HeadlessClis::builtin(run_files_root),
            test_program: None,
        }
    }

    #[must_use]
    pub fn with_test_program(agents: Arc<dyn AgentRegistry>, program: impl Into<String>) -> Self {
        Self {
            agents,
            stop_senders: Arc::new(Mutex::new(HashMap::new())),
            clis: HeadlessClis::builtin(PathBuf::new()),
            test_program: Some(program.into()),
        }
    }
}

async fn resolve_executable(
    agents: &dyn AgentRegistry,
    provider_slug: &str,
) -> Result<String, PortError> {
    let provider =
        agents.providers().iter().find(|p| p.kind().slug().as_str() == provider_slug).ok_or_else(
            || PortError::invalid("agent.unknown_provider", provider_slug.to_string()),
        )?;
    let detected = provider.detect().await?;
    detected.executable_path().map(str::to_owned).ok_or_else(|| PortError::Refused {
        code: "agent.not_installed",
        subject: provider_slug.to_string(),
    })
}

#[async_trait::async_trait]
impl AgentSessionTurnRunner for CliAgentSessionTurnRunner {
    async fn stop_turn(&self, session_id: &AgentSessionId) {
        let tx = {
            let mut map = self.stop_senders.lock().await;
            map.remove(session_id.as_str())
        };
        if let Some(tx) = tx {
            let _ = tx.send(());
        }
    }

    async fn run_turn(
        &self,
        session_id: &AgentSessionId,
        project_path: &ProjectPath,
        task: AgentTask,
    ) -> Result<AgentSessionTurnOutcome, PortError> {
        let (program, invocation, reader) = if let Some(program) = &self.test_program {
            let invocation = HeadlessInvocation::with_args(vec![task.prompt.clone()]);
            let reader: Box<dyn AgentOutputReader> = Box::new(PlainTextReader::default());
            (program.clone(), invocation, reader)
        } else {
            let program = resolve_executable(self.agents.as_ref(), &task.provider_slug).await?;
            let invocation = self.clis.invocation(Path::new(&program), &task).await?;
            let reader = self.clis.reader(&task, Path::new(project_path.as_str()))?;
            (program, invocation, reader)
        };

        let mut child = invocation
            .command(Path::new(&program), project_path.as_str())
            .spawn()
            .map_err(|e| PortError::Agent(format!("failed to spawn {program}: {e}")))?;
        let _run_files = invocation.feed(&mut child);
        let mut child_slot = Some(child);

        let (stop_tx, stop_rx) = oneshot::channel();
        self.stop_senders.lock().await.insert(session_id.as_str().to_owned(), stop_tx);

        let outcome = tokio::select! {
            output = async {
                let child = child_slot.take().expect("child process handle");
                child.wait_with_output().await
            } => {
                match output {
                    Ok(out) if out.status.success() => {
                        let stdout = String::from_utf8_lossy(&out.stdout);
                        let answer = read_all(reader, &stdout).answer_text();
                        if answer.is_empty() {
                            Err(PortError::Agent("empty agent response".to_owned()))
                        } else {
                            Ok(AgentSessionTurnOutcome::AssistantMessage(answer))
                        }
                    }
                    Ok(out) => {
                        let stderr = String::from_utf8_lossy(&out.stderr);
                        Err(PortError::Agent(format!("agent exited: {stderr}")))
                    }
                    Err(e) => Err(PortError::Agent(format!("wait {program}: {e}"))),
                }
            }
            _ = stop_rx => {
                if let Some(mut running) = child_slot.take() {
                    let _ = running.kill().await;
                    let _ = running.wait().await;
                }
                Ok(AgentSessionTurnOutcome::Stopped)
            }
        };

        self.stop_senders.lock().await.remove(session_id.as_str());
        outcome
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;
    use std::time::Duration;

    use application::agent::ports::AgentRegistry;
    use domain::{AgentExecutionSettings, AgentSessionId, PermissionCeiling, ProjectPath};

    use super::*;

    struct EmptyAgents;

    impl AgentRegistry for EmptyAgents {
        fn providers(&self) -> &[Box<dyn application::agent::ports::AgentProvider>] {
            &[]
        }

        fn rule_synchronizers(
            &self,
        ) -> &[Box<dyn application::agent::ports::AgentRuleSynchronizer>] {
            &[]
        }

        fn hook_installers(&self) -> &[Box<dyn application::agent::ports::AgentHookInstaller>] {
            &[]
        }
    }

    #[tokio::test]
    async fn stop_turn_terminates_long_running_process() {
        let runner =
            Arc::new(CliAgentSessionTurnRunner::with_test_program(Arc::new(EmptyAgents), "sleep"));
        let session_id = AgentSessionId::new("session-stop-test").expect("id");
        let project_path = ProjectPath::new(".").expect("path");

        let task = AgentTask {
            provider_slug: "mock".to_owned(),
            prompt: "30".to_owned(),
            settings: AgentExecutionSettings::without_profile(PermissionCeiling::ReadOnly),
            mcp_servers: vec![],
        };
        let session_for_task = session_id.clone();
        let runner_for_task = Arc::clone(&runner);
        let turn = tokio::spawn(async move {
            runner_for_task.run_turn(&session_for_task, &project_path, task).await
        });

        tokio::time::sleep(Duration::from_millis(150)).await;
        runner.stop_turn(&session_id).await;

        let join = tokio::time::timeout(Duration::from_secs(1), turn)
            .await
            .expect("turn should finish within one second")
            .expect("join");
        assert!(matches!(join, Ok(AgentSessionTurnOutcome::Stopped)));
    }
}
