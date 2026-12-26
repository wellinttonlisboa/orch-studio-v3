//! CLI-backed [`AgentRunExecutor`] for development and tests.

use std::collections::HashMap;
use std::process::Stdio;
use std::sync::Arc;

use orch_application::agent::ports::AgentRegistry;
use orch_application::board::ports::{AgentRunExecutor, AgentRunRegistry};
use orch_application::shared::ports::PortError;
use orch_domain::{
    AgentRunEvent, AgentRunId, AgentRunSnapshot, AgentRunSnapshotParams, AgentRunStatus, Card,
    CardId, CardPhase, ProjectId,
};
use tokio::io::{AsyncBufReadExt, BufReader};
use tokio::process::{Child, Command};
use tokio::sync::{Mutex, broadcast, oneshot};

enum TestRunKind {
    Echo,
    Sleep { seconds: u32 },
}

struct RunHandle {
    snapshot: AgentRunSnapshot,
    events: broadcast::Sender<AgentRunEvent>,
    stop_signal: Arc<Mutex<Option<oneshot::Sender<()>>>>,
    project_id: ProjectId,
}

/// Spawns agent CLI binaries and streams stdout/stderr as events.
pub struct CliAgentRunExecutor {
    runs: Arc<Mutex<HashMap<String, RunHandle>>>,
    clock: Arc<dyn orch_application::shared::ports::Clock>,
    agents: Option<Arc<dyn AgentRegistry>>,
    registry: Arc<dyn AgentRunRegistry>,
    test_run: Option<(String, TestRunKind)>,
}

impl CliAgentRunExecutor {
    /// Production executor resolving configured agent CLIs from `agents`.
    #[must_use]
    pub fn new(
        clock: Arc<dyn orch_application::shared::ports::Clock>,
        agents: Arc<dyn AgentRegistry>,
        registry: Arc<dyn AgentRunRegistry>,
    ) -> Self {
        Self {
            runs: Arc::new(Mutex::new(HashMap::new())),
            clock,
            agents: Some(agents),
            registry,
            test_run: None,
        }
    }

    /// Executor that runs `echo` with the prompt as a single argument (for tests).
    #[must_use]
    pub fn echo_for_tests(
        clock: Arc<dyn orch_application::shared::ports::Clock>,
        registry: Arc<dyn AgentRunRegistry + 'static>,
    ) -> Self {
        Self {
            runs: Arc::new(Mutex::new(HashMap::new())),
            clock,
            agents: None,
            registry,
            test_run: Some(("echo".to_owned(), TestRunKind::Echo)),
        }
    }

    /// Executor that runs `sleep` for unit tests of cancellation.
    #[must_use]
    pub fn sleep_for_tests(
        clock: Arc<dyn orch_application::shared::ports::Clock>,
        registry: Arc<dyn AgentRunRegistry + 'static>,
        seconds: u32,
    ) -> Self {
        Self {
            runs: Arc::new(Mutex::new(HashMap::new())),
            clock,
            agents: None,
            registry,
            test_run: Some(("sleep".to_owned(), TestRunKind::Sleep { seconds })),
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

fn make_run_id(
    card_id: &CardId,
    clock: &dyn orch_application::shared::ports::Clock,
) -> Result<AgentRunId, PortError> {
    let raw = format!("run-{}-{}", card_id.as_str(), clock.unix_millis());
    AgentRunId::new(raw).map_err(|e| PortError::Validation(e.to_string()))
}

async fn sync_registry(
    registry: &dyn AgentRunRegistry,
    project_id: &ProjectId,
    snapshot: &AgentRunSnapshot,
) {
    let _ = registry.upsert(project_id, snapshot.clone()).await;
}

fn transition_from_running(handle: &mut RunHandle, status: AgentRunStatus) -> bool {
    if handle.snapshot.status() != AgentRunStatus::Running {
        return false;
    }
    handle.snapshot.set_status(status);
    true
}

async fn pump_stream(
    mut reader: impl tokio::io::AsyncRead + Unpin,
    stream_label: &'static str,
    tx: broadcast::Sender<AgentRunEvent>,
) {
    let mut lines = BufReader::new(&mut reader).lines();
    while let Ok(Some(line)) = lines.next_line().await {
        if !line.is_empty() {
            let _ = tx.send(AgentRunEvent::OutputChunk {
                stream: stream_label.to_owned(),
                text: format!("{line}\n"),
            });
        }
    }
}

async fn wait_for_child(
    mut child: Child,
    mut stop_rx: oneshot::Receiver<()>,
) -> std::io::Result<std::process::ExitStatus> {
    tokio::select! {
        biased;
        _ = &mut stop_rx => {
            let _ = child.start_kill();
            child.wait().await
        }
        status = child.wait() => status,
    }
}

#[async_trait::async_trait]
impl AgentRunExecutor for CliAgentRunExecutor {
    async fn start(
        &self,
        project_id: &ProjectId,
        card: &Card,
        phase: CardPhase,
        provider_slug: &str,
        working_directory: &str,
        prompt: &str,
    ) -> Result<AgentRunSnapshot, PortError> {
        let program = if let Some((test_program, _)) = &self.test_run {
            test_program.clone()
        } else {
            let agents = self
                .agents
                .as_ref()
                .ok_or_else(|| PortError::Agent("agent registry not configured".to_owned()))?;
            resolve_executable(agents.as_ref(), provider_slug).await?
        };

        let run_id = make_run_id(card.id(), self.clock.as_ref())?;
        let (tx, _rx) = broadcast::channel(256);
        let started = self.clock.unix_millis();
        let snapshot = AgentRunSnapshot::from_params(AgentRunSnapshotParams {
            id: run_id.clone(),
            card_id: card.id().clone(),
            phase,
            provider_slug: provider_slug.to_owned(),
            status: AgentRunStatus::Running,
            input_tokens: 0,
            output_tokens: 0,
            estimated_cost_usd: 0.0,
            current_task: phase.as_str().to_owned(),
            started_at_unix_ms: started,
        });
        let (stop_tx, stop_rx) = oneshot::channel();
        let stop_signal = Arc::new(Mutex::new(Some(stop_tx)));
        {
            let mut runs = self.runs.lock().await;
            runs.insert(
                run_id.as_str().to_owned(),
                RunHandle {
                    snapshot: snapshot.clone(),
                    events: tx.clone(),
                    stop_signal: Arc::clone(&stop_signal),
                    project_id: project_id.clone(),
                },
            );
        }
        let _ = tx.send(AgentRunEvent::StatusChanged { status: AgentRunStatus::Running });
        sync_registry(self.registry.as_ref(), project_id, &snapshot).await;

        let mut command = Command::new(&program);
        command.current_dir(working_directory);
        match &self.test_run {
            Some((_, TestRunKind::Sleep { seconds })) => {
                command.arg(seconds.to_string());
            }
            Some((_, TestRunKind::Echo)) | None => {
                command.arg(prompt);
            }
        }
        command.stdin(Stdio::null());
        command.stdout(Stdio::piped());
        command.stderr(Stdio::piped());
        command.kill_on_drop(true);
        let mut child = command
            .spawn()
            .map_err(|e| PortError::Agent(format!("failed to spawn {program}: {e}")))?;

        let stdout = child.stdout.take();
        let stderr = child.stderr.take();

        let run_id_spawn = run_id.clone();
        let runs_weak = Arc::clone(&self.runs);
        let registry = Arc::clone(&self.registry);
        let project_id_spawn = project_id.clone();

        if let Some(stdout) = stdout {
            let tx_out = tx.clone();
            tokio::spawn(async move {
                pump_stream(stdout, "stdout", tx_out).await;
            });
        }
        if let Some(stderr) = stderr {
            let tx_err = tx.clone();
            tokio::spawn(async move {
                pump_stream(stderr, "stderr", tx_err).await;
            });
        }

        tokio::spawn(async move {
            let exit_status = wait_for_child(child, stop_rx).await;

            let follow_up = {
                let mut runs = runs_weak.lock().await;
                let Some(handle) = runs.get_mut(run_id_spawn.as_str()) else {
                    return;
                };
                let result = match exit_status {
                    Ok(status) => {
                        let terminal = if status.success() {
                            AgentRunStatus::Completed
                        } else {
                            AgentRunStatus::Failed
                        };
                        if transition_from_running(handle, terminal) {
                            Some((
                                terminal,
                                handle.events.clone(),
                                handle.snapshot.clone(),
                                if terminal == AgentRunStatus::Completed {
                                    AgentRunEvent::Completed
                                } else {
                                    AgentRunEvent::Failed {
                                        message: format!("exit {:?}", status.code()),
                                    }
                                },
                            ))
                        } else {
                            None
                        }
                    }
                    Err(err) => {
                        if transition_from_running(handle, AgentRunStatus::Failed) {
                            Some((
                                AgentRunStatus::Failed,
                                handle.events.clone(),
                                handle.snapshot.clone(),
                                AgentRunEvent::Failed { message: err.to_string() },
                            ))
                        } else {
                            None
                        }
                    }
                };
                drop(runs);
                result
            };

            if let Some((terminal, events, snapshot, tail_event)) = follow_up {
                let _ = events.send(AgentRunEvent::StatusChanged { status: terminal });
                let _ = events.send(tail_event);
                sync_registry(registry.as_ref(), &project_id_spawn, &snapshot).await;
            }
        });

        Ok(snapshot)
    }

    async fn subscribe(
        &self,
        run_id: &AgentRunId,
    ) -> Result<broadcast::Receiver<AgentRunEvent>, PortError> {
        let events = {
            let runs = self.runs.lock().await;
            let events = runs
                .get(run_id.as_str())
                .ok_or_else(|| PortError::NotFound("run not found".to_owned()))?
                .events
                .clone();
            drop(runs);
            events
        };
        Ok(events.subscribe())
    }

    async fn get_snapshot(
        &self,
        run_id: &AgentRunId,
    ) -> Result<Option<AgentRunSnapshot>, PortError> {
        let snapshot = {
            let runs = self.runs.lock().await;
            let snapshot = runs.get(run_id.as_str()).map(|h| h.snapshot.clone());
            drop(runs);
            snapshot
        };
        Ok(snapshot)
    }

    async fn stop(&self, run_id: &AgentRunId) -> Result<(), PortError> {
        let (events, stop_tx, project_id, snapshot) = {
            let mut runs = self.runs.lock().await;
            let handle = runs
                .get_mut(run_id.as_str())
                .ok_or_else(|| PortError::NotFound("run not found".to_owned()))?;
            let _ = transition_from_running(handle, AgentRunStatus::Stopped);
            let stop_tx = handle.stop_signal.lock().await.take();
            let picked = (
                handle.events.clone(),
                stop_tx,
                handle.project_id.clone(),
                handle.snapshot.clone(),
            );
            drop(runs);
            picked
        };
        sync_registry(self.registry.as_ref(), &project_id, &snapshot).await;
        let _ = events.send(AgentRunEvent::Stopped);
        if let Some(tx) = stop_tx {
            let _ = tx.send(());
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;
    use std::time::{Duration, Instant};

    use crate::board::in_memory_agent_run_registry::InMemoryAgentRunRegistry;
    use crate::system::SystemClock;
    use orch_domain::{Card, CardId, CreateCardParams};

    use super::*;

    fn sample_card(id: &str) -> Card {
        Card::create(CreateCardParams {
            id: CardId::new(id).expect("id"),
            title: "T".to_owned(),
            description: None,
            card_type: orch_domain::CardType::Feature,
            card_size: orch_domain::CardSize::Small,
            sprint_id: None,
            owner_handle: None,
        })
        .expect("card")
    }

    #[tokio::test]
    async fn echo_run_emits_output_and_completes() {
        let clock: Arc<dyn orch_application::shared::ports::Clock> = Arc::new(SystemClock);
        let registry: Arc<dyn AgentRunRegistry> = Arc::new(InMemoryAgentRunRegistry::new());
        let exec = CliAgentRunExecutor::echo_for_tests(Arc::clone(&clock), Arc::clone(&registry));
        let card = sample_card("c1");
        let project_id = ProjectId::new("p1").expect("id");
        let snap = exec
            .start(&project_id, &card, CardPhase::Specify, "mock", ".", "hello-run")
            .await
            .expect("start");
        let mut rx = exec.subscribe(snap.id()).await.expect("sub");
        let mut saw_output = false;
        for _ in 0..40 {
            if let Ok(AgentRunEvent::OutputChunk { text, .. }) = rx.try_recv() {
                assert!(text.contains("hello-run"));
                saw_output = true;
            }
            if rx.try_recv() == Ok(AgentRunEvent::Completed) {
                break;
            }
            tokio::time::sleep(Duration::from_millis(50)).await;
        }
        assert!(saw_output);
        for _ in 0..40 {
            if registry.active_for_card(&project_id, card.id()).await.expect("active").is_none() {
                break;
            }
            tokio::time::sleep(Duration::from_millis(50)).await;
        }
        assert!(registry.active_for_card(&project_id, card.id()).await.expect("active").is_none());
        let second = exec
            .start(&project_id, &card, CardPhase::Specify, "mock", ".", "again")
            .await
            .expect("second start");
        assert_ne!(snap.id().as_str(), second.id().as_str());
    }

    #[tokio::test]
    async fn stop_terminates_long_sleep_promptly() {
        let clock: Arc<dyn orch_application::shared::ports::Clock> = Arc::new(SystemClock);
        let registry: Arc<dyn AgentRunRegistry> = Arc::new(InMemoryAgentRunRegistry::new());
        let exec =
            CliAgentRunExecutor::sleep_for_tests(Arc::clone(&clock), Arc::clone(&registry), 30);
        let card = sample_card("c-sleep");
        let project_id = ProjectId::new("p1").expect("id");
        let snap = exec
            .start(&project_id, &card, CardPhase::Specify, "mock", ".", "ignored")
            .await
            .expect("start");
        let started = Instant::now();
        exec.stop(snap.id()).await.expect("stop");
        assert!(started.elapsed() < Duration::from_secs(1));
        for _ in 0..20 {
            if registry.active_for_card(&project_id, card.id()).await.expect("active").is_none() {
                return;
            }
            tokio::time::sleep(Duration::from_millis(25)).await;
        }
        panic!("run still active after stop");
    }
}
