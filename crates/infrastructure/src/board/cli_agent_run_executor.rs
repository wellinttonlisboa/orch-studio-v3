//! [`CliAgentRunExecutor`].

use std::path::Path;
use std::process::ExitStatus;
use std::sync::Arc;
use std::time::Duration;

use application::board::ports::{
    AgentRunExecutor, AgentRunHistory, AgentRunOutcome, AgentRunOutcomeApplier, AgentRunRegistry,
    AgentRunSubscription,
};
use application::settings::ports::UsagePrivacySettingsRepository;
use application::shared::ports::{Clock, PortError};
use application::vault::ports::VaultSecretRedactionSourcePort;
use domain::{
    AgentItemKind, AgentOutputChange, AgentRunEvent, AgentRunFailure, AgentRunId, AgentRunRecord,
    AgentRunSnapshot, AgentRunSnapshotParams, AgentRunStatus, AgentTask, Card, CardId, CardStage,
    ProjectId, SecretRedactor,
};
use tokio::io::{AsyncBufReadExt, AsyncRead, BufReader};
use tokio::process::Child;
use tokio::sync::oneshot;
use tokio::task::JoinHandle;
use tracing::warn;

use super::live_agent_runs::LiveAgentRuns;
use crate::agent::{AgentCommand, AgentCommands, AgentOutputReader};

/// An agent that implements a card works for long; this only ends one that hangs.
const DEFAULT_EXECUTION_TIMEOUT: Duration = Duration::from_hours(1);
/// Something that the program started may keep the output open after it ends.
const STREAM_DRAIN_TIMEOUT: Duration = Duration::from_secs(5);
/// Last words of the program kept to explain a failure.
const MAX_LAST_WORDS: usize = 2_000;

/// Where the results of a run go.
pub struct AgentRunResults {
    /// Runs that are happening, for the rest of the app.
    pub registry: Arc<dyn AgentRunRegistry>,
    /// Runs that ended.
    pub history: Arc<dyn AgentRunHistory>,
    /// Puts what the agent answered in the card.
    pub outcome_applier: Arc<dyn AgentRunOutcomeApplier>,
}

/// Starts agent CLIs and tells what they do while they work.
pub struct CliAgentRunExecutor {
    runs: LiveAgentRuns,
    clock: Arc<dyn Clock>,
    commands: Arc<dyn AgentCommands>,
    results: Arc<AgentRunResults>,
    execution_timeout: Duration,
    usage_privacy: Arc<dyn UsagePrivacySettingsRepository>,
    vault_redaction: Arc<dyn VaultSecretRedactionSourcePort>,
}

impl CliAgentRunExecutor {
    /// Starts what `commands` gives for each task.
    #[must_use]
    pub fn new(
        clock: Arc<dyn Clock>,
        commands: Arc<dyn AgentCommands>,
        results: AgentRunResults,
        usage_privacy: Arc<dyn UsagePrivacySettingsRepository>,
        vault_redaction: Arc<dyn VaultSecretRedactionSourcePort>,
    ) -> Self {
        Self {
            runs: LiveAgentRuns::default(),
            clock,
            commands,
            results: Arc::new(results),
            execution_timeout: DEFAULT_EXECUTION_TIMEOUT,
            usage_privacy,
            vault_redaction,
        }
    }

    /// Overrides the execution timeout (integration / unit tests).
    #[must_use]
    pub const fn with_execution_timeout(mut self, timeout: Duration) -> Self {
        self.execution_timeout = timeout;
        self
    }

    async fn redactor(&self) -> SecretRedactor {
        let wanted = self.usage_privacy.load().await.is_ok_and(|own| own.redact_vault_secrets());
        if !wanted {
            return SecretRedactor::default();
        }
        let literals = self.vault_redaction.load_redaction_literals().await.unwrap_or_default();
        let pairs = literals.into_iter().map(|row| (row.reference_label, row.plaintext));
        SecretRedactor::from_pairs(pairs.collect())
    }
}

/// One run, while its program works.
struct Follower {
    run_id: AgentRunId,
    runs: LiveAgentRuns,
    clock: Arc<dyn Clock>,
    redactor: SecretRedactor,
}

impl Follower {
    /// Reads what the program answers.
    async fn stdout(&self, output: impl AsyncRead + Unpin, mut reader: Box<dyn AgentOutputReader>) {
        let mut lines = Lines::new(output);
        while let Some(line) = lines.next().await {
            let line = self.redactor.redact(&line);
            self.take("stdout", &line, reader.read(&line));
        }
        self.apply(reader.end());
    }

    /// Reads what the program complains about, and gives its last words back.
    async fn stderr(&self, output: impl AsyncRead + Unpin) -> String {
        let mut lines = Lines::new(output);
        let mut last = String::new();
        while let Some(line) = lines.next().await {
            let line = self.redactor.redact(&line);
            self.take("stderr", &line, Vec::new());
            last.push_str(&line);
            last.push('\n');
            while last.len() > MAX_LAST_WORDS
                && let Some(end) = last[..last.len() - 1].find('\n')
            {
                last.drain(..=end);
            }
        }
        last
    }

    fn take(&self, stream: &str, line: &str, changes: Vec<AgentOutputChange>) {
        let text = format!("{line}\n");
        self.runs.change(&self.run_id, |record| {
            record.keep_raw(&text);
            vec![AgentRunEvent::OutputChunk { stream: stream.to_owned(), text }]
        });
        self.apply(changes);
    }

    fn apply(&self, changes: Vec<AgentOutputChange>) {
        let now = self.clock.unix_millis();
        self.runs.change(&self.run_id, |record| {
            changes.into_iter().filter_map(|change| record.apply(change, now)).collect()
        });
    }

    /// Puts what the program did not say in its format where a person finds it.
    fn explain_failure(&self, record: &mut AgentRunRecord, last_words: &str) {
        let told = |item: &domain::AgentItem| matches!(item.kind, AgentItemKind::Error { .. });
        if last_words.trim().is_empty() || record.log.items.iter().any(told) {
            return;
        }
        let change = AgentOutputChange::Started {
            id: "stderr".to_owned(),
            parent_id: None,
            kind: AgentItemKind::Error { message: last_words.trim().to_owned() },
        };
        record.apply(change, self.clock.unix_millis());
    }
}

/// Lines of a program. Text that is not UTF-8 does not end them.
struct Lines<R>(BufReader<R>, Vec<u8>);

impl<R: AsyncRead + Unpin> Lines<R> {
    fn new(output: R) -> Self {
        Self(BufReader::new(output), Vec::new())
    }

    async fn next(&mut self) -> Option<String> {
        self.1.clear();
        if self.0.read_until(b'\n', &mut self.1).await.ok()? == 0 {
            return None;
        }
        Some(String::from_utf8_lossy(&self.1).trim_end_matches(['\n', '\r']).to_owned())
    }
}

/// How a program ended.
enum End {
    Exited(std::io::Result<ExitStatus>),
    TimedOut(Duration),
}

async fn wait_for(mut child: Child, stop: oneshot::Receiver<()>, timeout: Duration) -> End {
    let stopped = tokio::select! {
        biased;
        Ok(()) = stop => true,
        status = child.wait() => return End::Exited(status),
        () = tokio::time::sleep(timeout) => false,
    };
    let _ = child.start_kill();
    let status = child.wait().await;
    if stopped { End::Exited(status) } else { End::TimedOut(timeout) }
}

/// Waits for the rest of an output, but not forever.
async fn drain<T: Default>(mut task: JoinHandle<T>) -> T {
    let read = tokio::time::timeout(STREAM_DRAIN_TIMEOUT, &mut task).await;
    task.abort();
    read.ok().and_then(Result::ok).unwrap_or_default()
}

/// Why the run failed, if it did.
fn failure(end: End, record: &AgentRunRecord) -> Option<AgentRunFailure> {
    let limited = record.log.limit.is_some();
    let ended = match end {
        End::TimedOut(timeout) => {
            let minutes = timeout.as_secs().div_ceil(60).to_string();
            return Some(AgentRunFailure::new("agent_run.timed_out", minutes));
        }
        End::Exited(Ok(status)) if status.success() => {
            // Some CLIs end well after telling that the plan ran out.
            if !limited || !record.log.answer_text().is_empty() {
                return None;
            }
            AgentRunFailure::new("agent_run.usage_limit", "")
        }
        End::Exited(Ok(status)) => {
            let code = status.code().map_or_else(|| "?".to_owned(), |code| code.to_string());
            AgentRunFailure::new("agent_run.exited", code)
        }
        End::Exited(Err(_)) => AgentRunFailure::new("internal.agent", ""),
    };
    Some(if limited { AgentRunFailure::new("agent_run.usage_limit", "") } else { ended })
}

/// Records how a run ended. Everything is saved first: whoever hears that it ended reads it.
async fn conclude(
    follower: &Follower,
    results: &AgentRunResults,
    project_id: ProjectId,
    card: Card,
    end: End,
    last_words: &str,
) {
    let Some(mut record) = follower.runs.record(&follower.run_id) else { return };
    let now = follower.clock.unix_millis();
    let stopped = record.snapshot.status() == AgentRunStatus::Stopped;
    let failure = if stopped { None } else { failure(end, &record) };
    let status = match &failure {
        _ if stopped => AgentRunStatus::Stopped,
        Some(_) => AgentRunStatus::Failed,
        None => AgentRunStatus::Completed,
    };
    if failure.is_some() {
        follower.explain_failure(&mut record, last_words);
    }
    let mut last = record.end(status, failure, now);
    if !stopped {
        let mut outcome = AgentRunOutcome { project_id: project_id.clone(), card, record };
        if let Err(error) = results.outcome_applier.apply(&outcome).await {
            let (code, subject) = error.message();
            outcome.record.snapshot.end(AgentRunStatus::Failed, now);
            outcome.record.failure = Some(AgentRunFailure::new(code, subject));
        }
        record = outcome.record;
    }
    if let Err(error) = results.history.save(&project_id, &record).await {
        warn!(%error, "the run ended but is not in the history");
    }
    let _ = results.registry.upsert(&project_id, record.snapshot.clone()).await;
    last.push(AgentRunEvent::StatusChanged { status: record.snapshot.status() });
    last.push(match record.failure {
        _ if stopped => AgentRunEvent::Stopped,
        Some(failure) => AgentRunEvent::Failed(failure),
        None => AgentRunEvent::Completed,
    });
    follower.runs.finish(&follower.run_id, last);
}

fn make_run_id(card_id: &CardId, clock: &dyn Clock) -> Result<AgentRunId, PortError> {
    let raw = format!("run-{}-{}", card_id.as_str(), clock.unix_millis());
    AgentRunId::new(raw).map_err(PortError::rejected)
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
        let AgentCommand { program, invocation, reader } =
            self.commands.command_for(&task, Path::new(working_directory)).await?;
        let redactor = self.redactor().await;
        let run_id = make_run_id(card.id(), self.clock.as_ref())?;
        let mut child = invocation
            .command(&program, working_directory)
            .spawn()
            .map_err(|e| PortError::Agent(format!("failed to spawn {}: {e}", program.display())))?;

        let snapshot = AgentRunSnapshot::from_params(AgentRunSnapshotParams {
            id: run_id.clone(),
            card_id: card.id().clone(),
            stage,
            provider_slug: task.provider_slug,
            status: AgentRunStatus::Running,
            started_at_unix_ms: self.clock.unix_millis(),
            finished_at_unix_ms: None,
        });
        let stop = self.runs.begin(project_id.clone(), AgentRunRecord::new(snapshot.clone()));
        let _ = self.results.registry.upsert(project_id, snapshot.clone()).await;

        let run_files = invocation.feed(&mut child);
        let follower = Arc::new(Follower {
            run_id,
            runs: self.runs.clone(),
            clock: Arc::clone(&self.clock),
            redactor,
        });
        let answers = child.stdout.take().map(|output| {
            let follower = Arc::clone(&follower);
            tokio::spawn(async move { follower.stdout(output, reader).await })
        });
        let complaints = child.stderr.take().map(|output| {
            let follower = Arc::clone(&follower);
            tokio::spawn(async move { follower.stderr(output).await })
        });
        let results = Arc::clone(&self.results);
        let (project_id, card, timeout) =
            (project_id.clone(), card.clone(), self.execution_timeout);
        tokio::spawn(async move {
            let end = wait_for(child, stop, timeout).await;
            drop(run_files);
            if let Some(answers) = answers {
                drain(answers).await;
            }
            let last_words = match complaints {
                Some(complaints) => drain(complaints).await,
                None => String::new(),
            };
            conclude(&follower, &results, project_id, card, end, &last_words).await;
        });
        Ok(snapshot)
    }

    async fn subscribe(
        &self,
        run_id: &AgentRunId,
    ) -> Result<Option<AgentRunSubscription>, PortError> {
        Ok(self.runs.subscribe(run_id))
    }

    async fn stop(&self, run_id: &AgentRunId) -> Result<(), PortError> {
        let (project_id, snapshot) = self
            .runs
            .stop(run_id, self.clock.unix_millis())
            .ok_or_else(|| PortError::missing("agent.run_not_found", ""))?;
        self.results.registry.upsert(&project_id, snapshot).await
    }
}

#[cfg(test)]
mod tests {
    use std::time::Instant;

    use application::vault::ports::VaultSecretRedactionLiteral;
    use async_trait::async_trait;
    use domain::CreateCardParams;
    use domain::{AgentExecutionSettings, AgentItemState, PermissionCeiling, UsagePrivacySettings};
    use tempfile::TempDir;

    use super::*;
    use crate::agent::{ClaudeCodeReader, HeadlessInvocation, ToolNames};
    use crate::board::{InMemoryAgentRunRegistry, SqliteAgentRunHistory};
    use crate::shared::database::Database;
    use crate::system::SystemClock;

    /// Runs a script of the shell, whatever the task, and reads it as Claude Code.
    struct Script(&'static str);

    #[async_trait]
    impl AgentCommands for Script {
        async fn command_for(
            &self,
            _: &AgentTask,
            folder: &Path,
        ) -> Result<AgentCommand, PortError> {
            Ok(AgentCommand {
                program: if self.0.is_empty() { "/no/such/agent" } else { "sh" }.into(),
                invocation: HeadlessInvocation::with_args(vec!["-c".into(), self.0.into()]),
                reader: Box::new(ClaudeCodeReader::new(ToolNames::new(folder, vec![]))),
            })
        }
    }

    struct Doubles;

    #[async_trait]
    impl AgentRunOutcomeApplier for Doubles {
        async fn apply(&self, _: &AgentRunOutcome) -> Result<(), PortError> {
            Ok(())
        }
    }

    #[async_trait]
    impl UsagePrivacySettingsRepository for Doubles {
        async fn load(&self) -> Result<UsagePrivacySettings, PortError> {
            Ok(UsagePrivacySettings::restore(true, true, 300))
        }

        async fn save(&self, _: &UsagePrivacySettings) -> Result<(), PortError> {
            Ok(())
        }
    }

    #[async_trait]
    impl VaultSecretRedactionSourcePort for Doubles {
        async fn load_redaction_literals(
            &self,
        ) -> Result<Vec<VaultSecretRedactionLiteral>, PortError> {
            Ok(vec![VaultSecretRedactionLiteral {
                reference_label: "TOKEN".to_owned(),
                plaintext: "s3cret-value".to_owned(),
            }])
        }
    }

    struct Bench {
        executor: CliAgentRunExecutor,
        registry: Arc<dyn AgentRunRegistry>,
        history: Arc<dyn AgentRunHistory>,
        project: ProjectId,
        card: Card,
        _dir: TempDir,
    }

    impl Bench {
        fn new(script: &'static str) -> Self {
            let dir = TempDir::new().expect("dir");
            let registry: Arc<dyn AgentRunRegistry> = Arc::new(InMemoryAgentRunRegistry::new());
            let history: Arc<dyn AgentRunHistory> =
                Arc::new(SqliteAgentRunHistory::new(Database::in_dir(dir.path())));
            let results = AgentRunResults {
                registry: Arc::clone(&registry),
                history: Arc::clone(&history),
                outcome_applier: Arc::new(Doubles),
            };
            let executor = CliAgentRunExecutor::new(
                Arc::new(SystemClock),
                Arc::new(Script(script)),
                results,
                Arc::new(Doubles),
                Arc::new(Doubles),
            );
            let card = Card::create(CreateCardParams {
                id: CardId::new("card").expect("id"),
                title: "T".to_owned(),
                description: None,
                card_type: domain::CardType::Feature,
                card_size: domain::CardSize::Small,
                sprint_id: None,
                owner_handle: None,
            })
            .expect("card");
            let project = ProjectId::new("p1").expect("id");
            Self { executor, registry, history, project, card, _dir: dir }
        }

        async fn start(&self) -> Result<AgentRunSnapshot, PortError> {
            let task = AgentTask {
                provider_slug: "claude_code".to_owned(),
                prompt: "do it".to_owned(),
                settings: AgentExecutionSettings::without_profile(PermissionCeiling::ReadOnly),
                mcp_servers: vec![],
            };
            self.executor.start(&self.project, &self.card, CardStage::Implement, ".", task).await
        }

        /// Follows a run to its end, and gives its events and what the history keeps.
        async fn follow(&self, run: &AgentRunSnapshot) -> (Vec<AgentRunEvent>, AgentRunRecord) {
            let mut events = Vec::new();
            if let Some(mut live) = self.executor.subscribe(run.id()).await.expect("subscribe") {
                while let Ok(event) = live.events.recv().await {
                    events.push(event);
                }
            }
            let record = self.history.find(&self.project, run.id()).await.expect("find");
            (events, record.expect("in the history"))
        }
    }

    #[tokio::test]
    async fn who_watches_sees_the_work_and_the_history_keeps_it() {
        let bench = Bench::new(
            r#"sleep 0.3
printf '\377 not json s3cret-value\n'
echo '{"type":"assistant","message":{"id":"m","content":[{"type":"tool_use","id":"t","name":"Bash","input":{"command":"ls"}}]}}'
echo '{"type":"user","message":{"content":[{"type":"tool_result","tool_use_id":"t","content":"a"}]}}'
echo '{"type":"result","is_error":false,"result":"Done","total_cost_usd":0.5,"usage":{"input_tokens":1,"output_tokens":2}}'"#,
        );
        let run = bench.start().await.expect("start");
        let (events, record) = bench.follow(&run).await;
        assert_eq!(events.last(), Some(&AgentRunEvent::Completed), "{events:?}");
        let items = events.iter().filter(|event| matches!(event, AgentRunEvent::Item(_)));
        assert_eq!(items.count(), 3, "an unknown line, a command, and its end: {events:?}");

        assert_eq!(record.snapshot.status(), AgentRunStatus::Completed);
        assert_eq!((record.log.items.len(), record.log.usage.cost_usd), (2, Some(0.5)));
        assert_eq!(record.log.answer_text(), "Done");
        assert!(record.raw.contains("not json") && !record.raw.contains("s3cret"));
        let active = bench.registry.active_for_card(&bench.project, bench.card.id()).await;
        assert!(active.expect("active").is_none());
        assert!(bench.executor.subscribe(run.id()).await.expect("subscribe").is_none());
    }

    #[tokio::test]
    async fn a_failure_is_explained_by_the_last_words_of_the_program() {
        let bench = Bench::new("sleep 0.2; echo 'not logged in' >&2; exit 3");
        let run = bench.start().await.expect("start");
        let (events, record) = bench.follow(&run).await;
        let failure = AgentRunFailure::new("agent_run.exited", "3");
        assert_eq!(events.last(), Some(&AgentRunEvent::Failed(failure.clone())));
        assert_eq!(record.failure, Some(failure));
        let AgentItemKind::Error { message } = &record.log.items[0].kind else {
            panic!("{:?}", record.log.items)
        };
        assert_eq!(message, "not logged in");
    }

    #[tokio::test]
    async fn a_plan_that_ran_out_is_not_a_common_failure() {
        let bench = Bench::new(
            r#"sleep 0.2; echo '{"type":"result","is_error":true,"result":"usage limit reached|1767225600"}'; exit 1"#,
        );
        let run = bench.start().await.expect("start");
        let (_, record) = bench.follow(&run).await;
        assert_eq!(record.failure.expect("failure").code, "agent_run.usage_limit");
        assert_eq!(record.log.limit.expect("limit").resets_at_unix_ms, Some(1_767_225_600_000));
    }

    #[tokio::test]
    async fn a_stopped_run_ends_at_once_and_keeps_what_it_did() {
        let bench = Bench::new(
            r#"echo '{"type":"assistant","message":{"id":"m","content":[{"type":"tool_use","id":"t","name":"Bash","input":{"command":"ls"}}]}}'; exec sleep 30"#,
        );
        let run = bench.start().await.expect("start");
        let begun = Instant::now();
        loop {
            let live = bench.executor.subscribe(run.id()).await.expect("live").expect("live");
            if !live.record.log.items.is_empty() {
                break;
            }
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
        let mut live = bench.executor.subscribe(run.id()).await.expect("live").expect("live");
        bench.executor.stop(run.id()).await.expect("stop");
        let active = bench.registry.active_for_card(&bench.project, bench.card.id()).await;
        assert!(active.expect("active").is_none());
        let mut last = None;
        while let Ok(event) = live.events.recv().await {
            last = Some(event);
        }
        assert_eq!(last, Some(AgentRunEvent::Stopped));
        assert!(begun.elapsed() < Duration::from_secs(4));
        let (_, record) = bench.follow(&run).await;
        assert_eq!(record.snapshot.status(), AgentRunStatus::Stopped);
        assert_eq!(record.log.items[0].state, AgentItemState::Interrupted);
    }

    #[tokio::test]
    async fn a_program_that_does_not_start_leaves_no_run() {
        let bench = Bench::new("");
        let error = bench.start().await.expect_err("no program");
        assert!(matches!(error, PortError::Agent(_)));
        let active = bench.registry.active_for_card(&bench.project, bench.card.id()).await;
        assert!(active.expect("active").is_none());
    }
}
