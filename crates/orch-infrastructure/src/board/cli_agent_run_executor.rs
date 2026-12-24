//! CLI-backed [`AgentRunExecutor`] for development and tests.

use std::collections::HashMap;
use std::sync::Arc;

use orch_application::board::ports::AgentRunExecutor;
use orch_application::shared::ports::PortError;
use orch_domain::{
    AgentRunEvent, AgentRunId, AgentRunSnapshot, AgentRunStatus, Card, CardId, CardPhase, ProjectId,
};
use tokio::process::Command;
use tokio::sync::{Mutex, broadcast};

struct RunHandle {
    snapshot: AgentRunSnapshot,
    events: broadcast::Sender<AgentRunEvent>,
}

/// Spawns shell commands and streams stdout as events.
pub struct CliAgentRunExecutor {
    runs: Arc<Mutex<HashMap<String, RunHandle>>>,
    clock: Arc<dyn orch_application::shared::ports::Clock>,
    /// Program invoked for each run (`echo` in unit tests).
    program: String,
    /// When true, append prompt to args instead of using `-c`.
    use_prompt_as_arg: bool,
}

impl CliAgentRunExecutor {
    /// Production-style executor using `$SHELL -c`.
    #[must_use]
    pub fn new(clock: Arc<dyn orch_application::shared::ports::Clock>) -> Self {
        Self {
            runs: Arc::new(Mutex::new(HashMap::new())),
            clock,
            program: std::env::var("SHELL").unwrap_or_else(|_| "/bin/sh".to_owned()),
            use_prompt_as_arg: false,
        }
    }

    /// Executor that runs `echo` with the prompt as a single argument (for tests).
    #[must_use]
    pub fn echo_for_tests(clock: Arc<dyn orch_application::shared::ports::Clock>) -> Self {
        Self {
            runs: Arc::new(Mutex::new(HashMap::new())),
            clock,
            program: "echo".to_owned(),
            use_prompt_as_arg: true,
        }
    }
}

fn make_run_id(
    card_id: &CardId,
    clock: &dyn orch_application::shared::ports::Clock,
) -> Result<AgentRunId, PortError> {
    let raw = format!("run-{}-{}", card_id.as_str(), clock.unix_millis());
    AgentRunId::new(raw).map_err(|e| PortError::Validation(e.to_string()))
}

#[async_trait::async_trait]
impl AgentRunExecutor for CliAgentRunExecutor {
    async fn start(
        &self,
        _project_id: &ProjectId,
        card: &Card,
        phase: CardPhase,
        provider_slug: &str,
        working_directory: &str,
        prompt: &str,
    ) -> Result<AgentRunSnapshot, PortError> {
        let run_id = make_run_id(card.id(), self.clock.as_ref())?;
        let (tx, _rx) = broadcast::channel(64);
        let started = self.clock.unix_millis();
        let snapshot = AgentRunSnapshot::new(
            run_id.clone(),
            card.id().clone(),
            phase,
            provider_slug,
            AgentRunStatus::Running,
            0,
            0,
            0.0,
            phase.as_str(),
            started,
        );
        {
            let mut runs = self.runs.lock().await;
            runs.insert(
                run_id.as_str().to_owned(),
                RunHandle { snapshot: snapshot.clone(), events: tx.clone() },
            );
        }
        let _ = tx.send(AgentRunEvent::StatusChanged { status: AgentRunStatus::Running });
        let run_id_spawn = run_id.clone();
        let runs_weak = Arc::clone(&self.runs);
        let prompt_owned = prompt.to_owned();
        let program = self.program.clone();
        let use_arg = self.use_prompt_as_arg;
        let wd = working_directory.to_owned();
        tokio::spawn(async move {
            let output = if use_arg {
                Command::new(&program).arg(&prompt_owned).current_dir(&wd).output().await
            } else {
                Command::new(&program).arg("-c").arg(&prompt_owned).current_dir(&wd).output().await
            };
            match output {
                Ok(out) => {
                    let text = String::from_utf8_lossy(&out.stdout).into_owned();
                    if !text.is_empty() {
                        let _ = tx
                            .send(AgentRunEvent::OutputChunk { stream: "stdout".to_owned(), text });
                    }
                    let status = if out.status.success() {
                        AgentRunStatus::Completed
                    } else {
                        AgentRunStatus::Failed
                    };
                    let _ = tx.send(AgentRunEvent::StatusChanged { status });
                    let _ = tx.send(if status == AgentRunStatus::Completed {
                        AgentRunEvent::Completed
                    } else {
                        AgentRunEvent::Failed { message: format!("exit {:?}", out.status.code()) }
                    });
                    let mut runs = runs_weak.lock().await;
                    if let Some(handle) = runs.get_mut(run_id_spawn.as_str()) {
                        handle.snapshot.set_status(status);
                    }
                }
                Err(err) => {
                    let _ = tx.send(AgentRunEvent::Failed { message: err.to_string() });
                    let mut runs = runs_weak.lock().await;
                    if let Some(handle) = runs.get_mut(run_id_spawn.as_str()) {
                        handle.snapshot.set_status(AgentRunStatus::Failed);
                    }
                }
            }
        });
        Ok(snapshot)
    }

    #[allow(clippy::significant_drop_tightening)]
    async fn subscribe(
        &self,
        run_id: &AgentRunId,
    ) -> Result<broadcast::Receiver<AgentRunEvent>, PortError> {
        let events = {
            let runs = self.runs.lock().await;
            let handle = runs
                .get(run_id.as_str())
                .ok_or_else(|| PortError::Validation("run not found".to_owned()))?;
            handle.events.clone()
        };
        Ok(events.subscribe())
    }

    async fn get_snapshot(
        &self,
        run_id: &AgentRunId,
    ) -> Result<Option<AgentRunSnapshot>, PortError> {
        let runs = self.runs.lock().await;
        Ok(runs.get(run_id.as_str()).map(|h| h.snapshot.clone()))
    }

    #[allow(clippy::significant_drop_tightening)]
    async fn stop(&self, run_id: &AgentRunId) -> Result<(), PortError> {
        let events = {
            let mut runs = self.runs.lock().await;
            let Some(handle) = runs.get_mut(run_id.as_str()) else {
                return Err(PortError::Validation("run not found".to_owned()));
            };
            handle.snapshot.set_status(AgentRunStatus::Stopped);
            handle.events.clone()
        };
        let _ = events.send(AgentRunEvent::Stopped);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use crate::system::SystemClock;
    use orch_domain::{Card, CardId, CreateCardParams};

    use super::*;

    #[tokio::test]
    async fn echo_run_emits_output_and_completes() {
        let clock: Arc<dyn orch_application::shared::ports::Clock> = Arc::new(SystemClock);
        let exec = CliAgentRunExecutor::echo_for_tests(Arc::clone(&clock));
        let card = Card::create(CreateCardParams {
            id: CardId::new("c1").expect("id"),
            title: "T".to_owned(),
            description: None,
            card_type: orch_domain::CardType::Feature,
            card_size: orch_domain::CardSize::Small,
            sprint_id: None,
        })
        .expect("card");
        let project_id = ProjectId::new("p1").expect("id");
        let snap = exec
            .start(&project_id, &card, CardPhase::Specify, "mock", ".", "hello-run")
            .await
            .expect("start");
        let mut rx = exec.subscribe(snap.id()).await.expect("sub");
        let mut saw_output = false;
        for _ in 0..20 {
            if let Ok(AgentRunEvent::OutputChunk { text, .. }) = rx.try_recv() {
                assert!(text.contains("hello-run"));
                saw_output = true;
            }
            if rx.try_recv() == Ok(AgentRunEvent::Completed) {
                break;
            }
            tokio::time::sleep(std::time::Duration::from_millis(50)).await;
        }
        assert!(saw_output);
        let final_snap = exec.get_snapshot(snap.id()).await.expect("snap").expect("some");
        assert!(matches!(final_snap.status(), AgentRunStatus::Completed | AgentRunStatus::Running));
    }
}
