//! [`CliAgentRunExecutor`].

use std::collections::HashMap;
use std::sync::Arc;
use std::time::Duration;

use orch_application::board::ports::{
    AgentRunExecutor, AgentRunOutcome, AgentRunOutcomeApplier, AgentRunRegistry,
};
use orch_application::settings::ports::UsagePrivacySettingsRepository;
use orch_application::shared::ports::PortError;
use orch_application::vault::ports::VaultSecretRedactionSourcePort;
use orch_domain::{
    AgentRunEvent, AgentRunId, AgentRunSnapshot, AgentRunSnapshotParams, AgentRunStatus, AgentTask,
    Card, CardId, CardStage, ProjectId, SecretRedactor,
};
use tokio::io::{AsyncBufReadExt, BufReader};
use tokio::process::Child;
use tokio::sync::{Mutex, broadcast, oneshot};
use tokio::task::JoinHandle;

use super::agent_run_response::parse_claude_json_response;
use crate::agent::{AgentCommand, AgentCommands};

const MAX_CAPTURE_BYTES: usize = 2 * 1024 * 1024;
const DEFAULT_EXECUTION_TIMEOUT: Duration = Duration::from_mins(10);
const STREAM_DRAIN_TIMEOUT: Duration = Duration::from_secs(5);

struct RunHandle {
    snapshot: AgentRunSnapshot,
    events: broadcast::Sender<AgentRunEvent>,
    stop_signal: Arc<Mutex<Option<oneshot::Sender<()>>>>,
    project_id: ProjectId,
    card: Card,
    stage: CardStage,
    working_directory: String,
}

/// Spawns agent CLI binaries and streams stdout/stderr as events.
pub struct CliAgentRunExecutor {
    runs: Arc<Mutex<HashMap<String, RunHandle>>>,
    clock: Arc<dyn orch_application::shared::ports::Clock>,
    commands: Arc<dyn AgentCommands>,
    registry: Arc<dyn AgentRunRegistry>,
    outcome_applier: Arc<dyn AgentRunOutcomeApplier>,
    execution_timeout: Duration,
    usage_privacy: Arc<dyn UsagePrivacySettingsRepository>,
    vault_redaction: Arc<dyn VaultSecretRedactionSourcePort>,
}

impl CliAgentRunExecutor {
    /// Starts what `commands` gives for each task.
    #[must_use]
    pub fn new(
        clock: Arc<dyn orch_application::shared::ports::Clock>,
        commands: Arc<dyn AgentCommands>,
        registry: Arc<dyn AgentRunRegistry>,
        outcome_applier: Arc<dyn AgentRunOutcomeApplier>,
        usage_privacy: Arc<dyn UsagePrivacySettingsRepository>,
        vault_redaction: Arc<dyn VaultSecretRedactionSourcePort>,
    ) -> Self {
        Self {
            runs: Arc::new(Mutex::new(HashMap::new())),
            clock,
            commands,
            registry,
            outcome_applier,
            execution_timeout: DEFAULT_EXECUTION_TIMEOUT,
            usage_privacy,
            vault_redaction,
        }
    }

    /// Overrides the execution timeout (integration / unit tests).
    #[must_use]
    pub fn with_execution_timeout(mut self, timeout: Duration) -> Self {
        self.execution_timeout = timeout;
        self
    }
}

fn make_run_id(
    card_id: &CardId,
    clock: &dyn orch_application::shared::ports::Clock,
) -> Result<AgentRunId, PortError> {
    let raw = format!("run-{}-{}", card_id.as_str(), clock.unix_millis());
    AgentRunId::new(raw).map_err(PortError::rejected)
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

async fn load_stream_redactor(
    usage_privacy: &dyn UsagePrivacySettingsRepository,
    vault_redaction: &dyn VaultSecretRedactionSourcePort,
) -> SecretRedactor {
    let Ok(privacy) = usage_privacy.load().await else {
        return SecretRedactor::default();
    };
    if !privacy.redact_vault_secrets() {
        return SecretRedactor::default();
    }
    let Ok(literals) = vault_redaction.load_redaction_literals().await else {
        return SecretRedactor::default();
    };
    let pairs =
        literals.into_iter().map(|row| (row.reference_label, row.plaintext)).collect::<Vec<_>>();
    SecretRedactor::from_pairs(pairs)
}

async fn pump_stream(
    mut reader: impl tokio::io::AsyncRead + Unpin,
    stream_label: &'static str,
    tx: broadcast::Sender<AgentRunEvent>,
    capture: Arc<Mutex<Vec<u8>>>,
    redactor: Arc<SecretRedactor>,
) {
    let mut lines = BufReader::new(&mut reader).lines();
    while let Ok(Some(line)) = lines.next_line().await {
        if line.is_empty() {
            continue;
        }
        let safe_line = redactor.redact(&line);
        let chunk = format!("{safe_line}\n");
        let _ = tx.send(AgentRunEvent::OutputChunk {
            stream: stream_label.to_owned(),
            text: chunk.clone(),
        });
        let mut buf = capture.lock().await;
        if buf.len() < MAX_CAPTURE_BYTES {
            let room = MAX_CAPTURE_BYTES.saturating_sub(buf.len());
            buf.extend_from_slice(&chunk.as_bytes()[..chunk.len().min(room)]);
        }
    }
}

enum ChildWaitResult {
    Exited(std::io::Result<std::process::ExitStatus>),
    Stopped(std::io::Result<std::process::ExitStatus>),
    TimedOut,
}

async fn wait_for_child(
    mut child: Child,
    mut stop_rx: oneshot::Receiver<()>,
    execution_timeout: Duration,
) -> ChildWaitResult {
    tokio::select! {
        biased;
        _ = &mut stop_rx => {
            let _ = child.start_kill();
            ChildWaitResult::Stopped(child.wait().await)
        }
        status = child.wait() => ChildWaitResult::Exited(status),
        () = tokio::time::sleep(execution_timeout) => {
            let _ = child.start_kill();
            let _ = child.wait().await;
            ChildWaitResult::TimedOut
        }
    }
}

async fn drain_stream_task(task: JoinHandle<()>) {
    let _ = tokio::time::timeout(STREAM_DRAIN_TIMEOUT, task).await;
}

fn apply_stdout_metrics(provider_slug: &str, stdout: &str, snapshot: &mut AgentRunSnapshot) {
    if (provider_slug == "claude_code" || provider_slug == "cursor_cli")
        && let Some(parsed) = parse_claude_json_response(stdout)
    {
        snapshot.apply_metrics(
            parsed.input_tokens,
            parsed.output_tokens,
            parsed.total_cost_usd,
            None,
        );
    }
}

#[async_trait::async_trait]
impl AgentRunExecutor for CliAgentRunExecutor {
    async fn start(
        &self,
        project_id: &ProjectId,
        card: &Card,
        stage: CardStage,
        working_directory: &str,
        task: AgentTask,
    ) -> Result<AgentRunSnapshot, PortError> {
        let provider_slug = task.provider_slug.as_str();
        let AgentCommand { program, invocation } = self.commands.command_for(&task).await?;

        let run_id = make_run_id(card.id(), self.clock.as_ref())?;
        let (tx, _rx) = broadcast::channel(256);

        let mut child = invocation
            .command(&program, working_directory)
            .spawn()
            .map_err(|e| PortError::Agent(format!("failed to spawn {}: {e}", program.display())))?;

        let started = self.clock.unix_millis();
        let snapshot = AgentRunSnapshot::from_params(AgentRunSnapshotParams {
            id: run_id.clone(),
            card_id: card.id().clone(),
            stage,
            provider_slug: provider_slug.to_owned(),
            status: AgentRunStatus::Running,
            input_tokens: 0,
            output_tokens: 0,
            estimated_cost_usd: 0.0,
            current_task: stage.as_str().to_owned(),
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
                    card: card.clone(),
                    stage,
                    working_directory: working_directory.to_owned(),
                },
            );
        }
        let _ = tx.send(AgentRunEvent::StatusChanged { status: AgentRunStatus::Running });
        sync_registry(self.registry.as_ref(), project_id, &snapshot).await;

        let run_files = invocation.feed(&mut child);

        let stdout_capture = Arc::new(Mutex::new(Vec::new()));
        let stderr_capture = Arc::new(Mutex::new(Vec::new()));

        let stdout = child.stdout.take();
        let stderr = child.stderr.take();

        let run_id_spawn = run_id.clone();
        let runs_weak = Arc::clone(&self.runs);
        let registry = Arc::clone(&self.registry);
        let outcome_applier = Arc::clone(&self.outcome_applier);
        let provider_slug_spawn = provider_slug.to_owned();
        let clock = Arc::clone(&self.clock);
        let execution_timeout = self.execution_timeout;
        let usage_privacy = Arc::clone(&self.usage_privacy);
        let vault_redaction = Arc::clone(&self.vault_redaction);

        tokio::spawn(async move {
            let redactor = Arc::new(
                load_stream_redactor(usage_privacy.as_ref(), vault_redaction.as_ref()).await,
            );

            let stdout_task = stdout.map(|stdout| {
                let tx_out = tx.clone();
                let cap = Arc::clone(&stdout_capture);
                let redactor = Arc::clone(&redactor);
                tokio::spawn(async move {
                    pump_stream(stdout, "stdout", tx_out, cap, redactor).await;
                })
            });
            let stderr_task = stderr.map(|stderr| {
                let tx_err = tx.clone();
                let cap = Arc::clone(&stderr_capture);
                let redactor = Arc::clone(&redactor);
                tokio::spawn(async move {
                    pump_stream(stderr, "stderr", tx_err, cap, redactor).await;
                })
            });

            let child_wait = wait_for_child(child, stop_rx, execution_timeout).await;
            drop(run_files);
            if let Some(task) = stdout_task {
                drain_stream_task(task).await;
            }
            if let Some(task) = stderr_task {
                drain_stream_task(task).await;
            }

            let stdout = String::from_utf8_lossy(&stdout_capture.lock().await).into_owned();
            let stderr = String::from_utf8_lossy(&stderr_capture.lock().await).into_owned();
            let finished_at = clock.unix_millis();

            let follow_up = {
                let mut runs = runs_weak.lock().await;
                let Some(handle) = runs.get_mut(run_id_spawn.as_str()) else {
                    return;
                };
                apply_stdout_metrics(&provider_slug_spawn, &stdout, &mut handle.snapshot);
                let result = match child_wait {
                    ChildWaitResult::TimedOut => {
                        let message = format!(
                            "execution timed out after {} seconds",
                            execution_timeout.as_secs()
                        );
                        if transition_from_running(handle, AgentRunStatus::Failed) {
                            Some((
                                AgentRunStatus::Failed,
                                handle.events.clone(),
                                handle.snapshot.clone(),
                                AgentRunEvent::Failed {
                                    code: "agent_run.timed_out".to_owned(),
                                    subject: execution_timeout.as_secs().to_string(),
                                },
                                handle.project_id.clone(),
                                handle.card.clone(),
                                handle.stage,
                                handle.working_directory.clone(),
                                Some(message),
                            ))
                        } else {
                            None
                        }
                    }
                    ChildWaitResult::Stopped(wait) | ChildWaitResult::Exited(wait) => match wait {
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
                                            code: "agent_run.exited".to_owned(),
                                            subject: status.code().map_or_else(
                                                || "?".to_owned(),
                                                |code| code.to_string(),
                                            ),
                                        }
                                    },
                                    handle.project_id.clone(),
                                    handle.card.clone(),
                                    handle.stage,
                                    handle.working_directory.clone(),
                                    if terminal == AgentRunStatus::Failed {
                                        Some(format!("exit {:?}", status.code()))
                                    } else {
                                        None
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
                                    AgentRunEvent::Failed {
                                        code: "internal.agent".to_owned(),
                                        subject: String::new(),
                                    },
                                    handle.project_id.clone(),
                                    handle.card.clone(),
                                    handle.stage,
                                    handle.working_directory.clone(),
                                    Some(err.to_string()),
                                ))
                            } else {
                                None
                            }
                        }
                    },
                };
                drop(runs);
                result
            };

            if let Some((
                terminal,
                events,
                mut snapshot,
                mut tail_event,
                project_id,
                card,
                stage,
                _working_directory,
                failure_message,
            )) = follow_up
            {
                // The results are saved first: whoever hears that the run ended reads them.
                let outcome = AgentRunOutcome {
                    project_id: project_id.clone(),
                    card,
                    stage,
                    provider_slug: provider_slug_spawn,
                    run_id: run_id_spawn.clone(),
                    terminal_status: terminal,
                    stdout,
                    stderr,
                    input_tokens: snapshot.input_tokens(),
                    output_tokens: snapshot.output_tokens(),
                    estimated_cost_usd: snapshot.estimated_cost_usd(),
                    failure_message,
                    started_at_unix_ms: snapshot.started_at_unix_ms(),
                    finished_at_unix_ms: finished_at,
                };
                if let Err(err) = outcome_applier.apply(outcome).await {
                    let (code, subject) = err.message();
                    tail_event = AgentRunEvent::Failed {
                        code: code.to_owned(),
                        subject: subject.to_owned(),
                    };
                    snapshot.set_status(AgentRunStatus::Failed);
                    if let Some(handle) = runs_weak.lock().await.get_mut(run_id_spawn.as_str()) {
                        handle.snapshot.set_status(AgentRunStatus::Failed);
                    }
                }
                sync_registry(registry.as_ref(), &project_id, &snapshot).await;
                let _ = events.send(AgentRunEvent::StatusChanged { status: snapshot.status() });
                let _ = events.send(tail_event);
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
                .ok_or_else(|| PortError::missing("agent.run_not_found", ""))?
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
                .ok_or_else(|| PortError::missing("agent.run_not_found", ""))?;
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

    use async_trait::async_trait;
    use orch_application::board::ports::AgentRunOutcomeApplier;
    use orch_application::settings::ports::UsagePrivacySettingsRepository;
    use orch_application::vault::ports::{
        VaultSecretRedactionLiteral, VaultSecretRedactionSourcePort,
    };
    use orch_domain::{AgentExecutionSettings, PermissionCeiling, UsagePrivacySettings};

    use crate::agent::HeadlessInvocation;
    use crate::board::in_memory_agent_run_registry::InMemoryAgentRunRegistry;
    use crate::system::SystemClock;
    use orch_domain::{Card, CardId, CreateCardParams};

    use super::*;

    /// Starts one program, whatever the task.
    struct OneProgram(&'static str, Vec<String>);

    #[async_trait]
    impl AgentCommands for OneProgram {
        async fn command_for(&self, _task: &AgentTask) -> Result<AgentCommand, PortError> {
            let invocation = HeadlessInvocation::with_args(self.1.clone());
            Ok(AgentCommand { program: self.0.into(), invocation })
        }
    }

    fn one_program(program: &'static str, arg: &str) -> Arc<dyn AgentCommands> {
        Arc::new(OneProgram(program, vec![arg.to_owned()]))
    }

    struct NoopApplier;

    #[async_trait]
    impl AgentRunOutcomeApplier for NoopApplier {
        async fn apply(&self, _outcome: AgentRunOutcome) -> Result<(), PortError> {
            Ok(())
        }
    }

    fn noop_applier() -> Arc<dyn AgentRunOutcomeApplier> {
        Arc::new(NoopApplier)
    }

    struct TestUsagePrivacy;

    #[async_trait]
    impl UsagePrivacySettingsRepository for TestUsagePrivacy {
        async fn load(&self) -> Result<UsagePrivacySettings, PortError> {
            Ok(UsagePrivacySettings::restore(false, false, 300))
        }

        async fn save(&self, _settings: &UsagePrivacySettings) -> Result<(), PortError> {
            Ok(())
        }
    }

    struct TestVaultRedaction;

    #[async_trait]
    impl VaultSecretRedactionSourcePort for TestVaultRedaction {
        async fn load_redaction_literals(
            &self,
        ) -> Result<Vec<VaultSecretRedactionLiteral>, PortError> {
            Ok(vec![])
        }
    }

    fn stream_redaction_deps()
    -> (Arc<dyn UsagePrivacySettingsRepository>, Arc<dyn VaultSecretRedactionSourcePort>) {
        (Arc::new(TestUsagePrivacy), Arc::new(TestVaultRedaction))
    }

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

    fn task(prompt: &str) -> AgentTask {
        AgentTask {
            provider_slug: "mock".to_owned(),
            prompt: prompt.to_owned(),
            settings: AgentExecutionSettings::without_profile(PermissionCeiling::ReadOnly),
            mcp_servers: vec![],
        }
    }

    #[tokio::test]
    async fn echo_run_emits_output_and_completes() {
        let clock: Arc<dyn orch_application::shared::ports::Clock> = Arc::new(SystemClock);
        let registry: Arc<dyn AgentRunRegistry> = Arc::new(InMemoryAgentRunRegistry::new());
        let (usage_privacy, vault_redaction) = stream_redaction_deps();
        let exec = CliAgentRunExecutor::new(
            Arc::clone(&clock),
            one_program("echo", "hello-run"),
            Arc::clone(&registry),
            noop_applier(),
            usage_privacy,
            vault_redaction,
        );
        let card = sample_card("c1");
        let project_id = ProjectId::new("p1").expect("id");
        let snap = exec
            .start(&project_id, &card, CardStage::Specify, ".", task("hello-run"))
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
            .start(&project_id, &card, CardStage::Specify, ".", task("again"))
            .await
            .expect("second start");
        assert_ne!(snap.id().as_str(), second.id().as_str());
    }

    #[tokio::test]
    async fn stop_terminates_long_sleep_promptly() {
        let clock: Arc<dyn orch_application::shared::ports::Clock> = Arc::new(SystemClock);
        let registry: Arc<dyn AgentRunRegistry> = Arc::new(InMemoryAgentRunRegistry::new());
        let (usage_privacy, vault_redaction) = stream_redaction_deps();
        let exec = CliAgentRunExecutor::new(
            Arc::clone(&clock),
            one_program("sleep", "30"),
            Arc::clone(&registry),
            noop_applier(),
            usage_privacy,
            vault_redaction,
        );
        let card = sample_card("c-sleep");
        let project_id = ProjectId::new("p1").expect("id");
        let snap = exec
            .start(&project_id, &card, CardStage::Specify, ".", task("ignored"))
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

    #[tokio::test]
    async fn spawn_failure_does_not_leave_active_run() {
        let clock: Arc<dyn orch_application::shared::ports::Clock> = Arc::new(SystemClock);
        let registry: Arc<dyn AgentRunRegistry> = Arc::new(InMemoryAgentRunRegistry::new());
        let (usage_privacy, vault_redaction) = stream_redaction_deps();
        let exec = CliAgentRunExecutor::new(
            Arc::clone(&clock),
            one_program("/orch-studio/no-such-agent-binary", "prompt"),
            Arc::clone(&registry),
            noop_applier(),
            usage_privacy,
            vault_redaction,
        );
        let card = sample_card("c-spawn-fail");
        let project_id = ProjectId::new("p1").expect("id");
        let err = exec
            .start(&project_id, &card, CardStage::Specify, ".", task("prompt"))
            .await
            .expect_err("spawn should fail");
        assert!(matches!(err, PortError::Agent(_)));
        assert!(registry.active_for_card(&project_id, card.id()).await.expect("active").is_none());
    }
}
