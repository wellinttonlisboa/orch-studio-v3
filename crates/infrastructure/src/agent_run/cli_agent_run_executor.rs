//! [`CliAgentRunExecutor`].

use std::path::Path;
use std::pin::pin;
use std::process::ExitStatus;
use std::sync::Arc;
use std::time::Duration;

use application::agent_run::ports::{
    AgentRunEnds, AgentRunExecutor, AgentRunHistory, AgentRunOutcome, AgentRunOutcomeApplier,
    AgentRunRegistry, AgentRunSubscription, NewAgentRun,
};
use application::settings::ports::UsagePrivacySettingsRepository;
use application::shared::ports::{Clock, PortError, domain_unix_ms};
use application::shared::unique_entity_id::unique_entity_id;
use application::vault::ports::VaultSecretRedactionSourcePort;
use domain::{
    AgentItemKind, AgentOutputChange, AgentRequestAnswer, AgentRequestError, AgentRunEvent,
    AgentRunFailure, AgentRunId, AgentRunRecord, AgentRunSnapshot, AgentRunSnapshotParams,
    AgentRunStatus, ProjectId, QuestionAnswer, SecretRedactor,
};
use tokio::io::{AsyncBufReadExt, AsyncRead, BufReader};
use tokio::process::Child;
use tokio::sync::{Mutex, oneshot};
use tokio::task::JoinHandle;
use tracing::warn;

use super::live_agent_runs::LiveAgentRuns;
use super::run_voice::RunVoice;
use crate::agent::{AgentCommand, AgentCommands, WorkEnd};

/// An agent that implements a card works for long; this only ends one that hangs. The time it
/// waits for a person does not count.
const DEFAULT_EXECUTION_TIMEOUT: Duration = Duration::from_hours(1);
/// A program that told the end of its work, and heard that nothing else comes, ends by itself.
const GOODBYE_TIMEOUT: Duration = Duration::from_secs(30);
/// Most of the work that is lost when the app closes in the middle.
const SAVE_EVERY: Duration = Duration::from_secs(3);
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
    /// Tells who waits for the agent to end.
    pub ends: Arc<dyn AgentRunEnds>,
}

/// Starts agent CLIs and tells what they do while they work.
pub struct CliAgentRunExecutor {
    runs: LiveAgentRuns,
    register: Register,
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
        let runs = LiveAgentRuns::default();
        let results = Arc::new(results);
        Self {
            register: Register {
                runs: runs.clone(),
                registry: Arc::clone(&results.registry),
                turn: Arc::default(),
            },
            runs,
            clock,
            commands,
            results,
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

/// Tells the rest of the app where a run stands. One at a time, so the last word is the newest.
#[derive(Clone)]
struct Register {
    runs: LiveAgentRuns,
    registry: Arc<dyn AgentRunRegistry>,
    turn: Arc<Mutex<()>>,
}

impl Register {
    async fn tell(&self, run_id: &AgentRunId) {
        let _turn = self.turn.lock().await;
        if let Some((project_id, snapshot, _)) = self.runs.find(run_id) {
            let _ = self.registry.upsert(&project_id, snapshot).await;
        }
    }
}

/// One run, while its program works.
struct Follower {
    run_id: AgentRunId,
    runs: LiveAgentRuns,
    register: Register,
    voice: Arc<RunVoice>,
    clock: Arc<dyn Clock>,
    redactor: SecretRedactor,
}

impl Follower {
    /// Reads what the program answers.
    async fn stdout(&self, output: impl AsyncRead + Unpin) {
        let mut lines = Lines::new(output);
        while let Some(line) = lines.next().await {
            let shown = self.redactor.redact(&line);
            self.show("stdout", &shown);
            self.apply(self.voice.hear(&line, &shown)).await;
        }
        self.apply(self.voice.end()).await;
    }

    /// Reads what the program complains about, and gives its last words back.
    async fn stderr(&self, output: impl AsyncRead + Unpin) -> String {
        let mut lines = Lines::new(output);
        let mut last = String::new();
        while let Some(line) = lines.next().await {
            let line = self.redactor.redact(&line);
            self.show("stderr", &line);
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

    fn show(&self, stream: &str, line: &str) {
        let text = format!("{line}\n");
        self.runs.change(&self.run_id, |record| {
            record.keep_raw(&text);
            vec![AgentRunEvent::OutputChunk { stream: stream.to_owned(), text }]
        });
    }

    async fn apply(&self, changes: Vec<AgentOutputChange>) {
        let now = self.clock.unix_millis();
        let waits_or_goes_on = self.runs.change(&self.run_id, |record| {
            changes.into_iter().filter_map(|change| record.apply(change, now)).collect()
        });
        if waits_or_goes_on {
            self.register.tell(&self.run_id).await;
        }
    }

    fn waits_for_person(&self) -> bool {
        self.runs.find(&self.run_id).is_some_and(|(_, run, _)| run.waits_for_person())
    }

    /// Waits for the program to end, to be stopped, or to take too long.
    async fn wait_for(
        &self,
        mut child: Child,
        mut stop: oneshot::Receiver<()>,
        timeout: Duration,
    ) -> End {
        let look = (timeout / 20).clamp(Duration::from_millis(10), Duration::from_secs(1));
        let mut worked = Duration::ZERO;
        let end = loop {
            tokio::select! {
                biased;
                Ok(()) = &mut stop => break None,
                status = child.wait() => return End::Exited(status),
                () = tokio::time::sleep(look) => {}
            }
            self.runs.tell_printed(&self.run_id, |own| self.redactor.redact(own));
            if self.voice.over().is_some_and(|(_, since)| since.elapsed() > GOODBYE_TIMEOUT) {
                break Some(End::Told);
            }
            if !self.waits_for_person() {
                worked += look;
            }
            if worked >= timeout {
                break Some(End::TimedOut(timeout));
            }
        };
        let _ = child.start_kill();
        let status = child.wait().await;
        end.unwrap_or(End::Exited(status))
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
    /// It told the end of the work and stayed.
    Told,
    TimedOut(Duration),
}

/// Waits for the rest of an output, but not forever.
async fn drain<T: Default>(mut task: JoinHandle<T>) -> T {
    let read = tokio::time::timeout(STREAM_DRAIN_TIMEOUT, &mut task).await;
    task.abort();
    read.ok().and_then(Result::ok).unwrap_or_default()
}

/// Why the run failed, if it did.
fn failure(end: End, told: Option<WorkEnd>, record: &AgentRunRecord) -> Option<AgentRunFailure> {
    let limited = record.log.limit.is_some();
    let ended = match end {
        End::TimedOut(timeout) => {
            let minutes = timeout.as_secs().div_ceil(60).to_string();
            return Some(AgentRunFailure::new("agent_run.timed_out", minutes));
        }
        End::Told if told == Some(WorkEnd::Done) => return None,
        End::Exited(Ok(status)) if status.success() && told != Some(WorkEnd::Failed) => {
            // Some CLIs end well after telling that the plan ran out.
            if !limited || !record.log.answer_text().is_empty() {
                return None;
            }
            AgentRunFailure::new("agent_run.usage_limit", "")
        }
        End::Exited(Ok(status)) if !status.success() => {
            let code = status.code().map_or_else(|| "?".to_owned(), |code| code.to_string());
            AgentRunFailure::new("agent_run.exited", code)
        }
        End::Exited(Ok(_)) | End::Told => AgentRunFailure::new("agent_run.told_failure", ""),
        End::Exited(Err(_)) => AgentRunFailure::new("internal.agent", ""),
    };
    Some(if limited { AgentRunFailure::new("agent_run.usage_limit", "") } else { ended })
}

/// Records how a run ended. Everything is saved first: whoever hears that it ended reads it.
async fn conclude(
    follower: &Follower,
    results: &AgentRunResults,
    project_id: ProjectId,
    end: End,
    last_words: &str,
) {
    let Some(mut record) = follower.runs.record(&follower.run_id) else { return };
    let now = follower.clock.unix_millis();
    let stopped = record.snapshot.status() == AgentRunStatus::Stopped;
    let told = match follower.voice.over() {
        Some((told, _)) => Some(told),
        // In a conversation the end is told; without it the program left in the middle.
        None => record.snapshot.takes_answers().then_some(WorkEnd::Failed),
    };
    let failure = if stopped { None } else { failure(end, told, &record) };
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
        let mut outcome = AgentRunOutcome { project_id: project_id.clone(), record };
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
    follower.runs.change(&follower.run_id, |live| {
        live.snapshot = record.snapshot.clone();
        Vec::new()
    });
    follower.register.tell(&follower.run_id).await;
    last.push(AgentRunEvent::StatusChanged { status: record.snapshot.status() });
    last.push(match record.failure {
        _ if stopped => AgentRunEvent::Stopped,
        Some(failure) => AgentRunEvent::Failed(failure),
        None => AgentRunEvent::Completed,
    });
    follower.runs.finish(&follower.run_id, last);
    results.ends.tell(&project_id, record.snapshot.owner());
}

fn refused(error: AgentRequestError) -> PortError {
    match error {
        AgentRequestError::AnswerDoesNotFit => PortError::rejected(error),
        AgentRequestError::NotWaiting | AgentRequestError::AlreadyAnswered => {
            PortError::Refused { code: error.code(), subject: String::new() }
        }
    }
}

/// The answer as the run keeps it. The program gets it as it was written.
fn without_secrets(redactor: &SecretRedactor, answer: &AgentRequestAnswer) -> AgentRequestAnswer {
    let AgentRequestAnswer::Answer(answers) = answer else { return answer.clone() };
    let own = answers.iter().map(|own| QuestionAnswer {
        question_id: own.question_id.clone(),
        words: own.words.iter().map(|words| redactor.redact(words)).collect(),
    });
    AgentRequestAnswer::Answer(own.collect())
}

#[async_trait::async_trait]
impl AgentRunExecutor for CliAgentRunExecutor {
    fn next_id(&self) -> Result<AgentRunId, PortError> {
        let now = domain_unix_ms(self.clock.as_ref())?;
        AgentRunId::new(unique_entity_id("run", now)).map_err(PortError::rejected)
    }

    async fn start(&self, run: NewAgentRun) -> Result<AgentRunSnapshot, PortError> {
        let NewAgentRun { id: run_id, project_id, owner, stage, working_directory, task } = run;
        let AgentCommand { program, invocation, dialogue } =
            self.commands.command_for(&task, Path::new(&working_directory)).await?;
        let redactor = self.redactor().await;
        let mut child = invocation
            .command(&program, &working_directory)
            .spawn()
            .map_err(|e| PortError::Agent(format!("failed to spawn {}: {e}", program.display())))?;

        let snapshot = AgentRunSnapshot::from_params(AgentRunSnapshotParams {
            id: run_id.clone(),
            owner,
            stage,
            provider_slug: task.provider_slug,
            status: AgentRunStatus::Running,
            takes_answers: dialogue.takes_answers(),
            started_at_unix_ms: self.clock.unix_millis(),
            finished_at_unix_ms: None,
        });
        let run_files = invocation.feed(&mut child);
        // What is left open belongs to the conversation.
        let voice = Arc::new(RunVoice::begin(dialogue, child.stdin.take()));
        let record = AgentRunRecord::new(snapshot.clone());
        let stop = self.runs.begin(project_id.clone(), record, Arc::clone(&voice));
        self.register.tell(&run_id).await;

        let follower = Arc::new(Follower {
            run_id,
            runs: self.runs.clone(),
            register: self.register.clone(),
            voice,
            clock: Arc::clone(&self.clock),
            redactor,
        });
        let answers = child.stdout.take().map(|output| {
            let follower = Arc::clone(&follower);
            tokio::spawn(async move { follower.stdout(output).await })
        });
        let complaints = child.stderr.take().map(|output| {
            let follower = Arc::clone(&follower);
            tokio::spawn(async move { follower.stderr(output).await })
        });
        let results = Arc::clone(&self.results);
        let timeout = self.execution_timeout;
        tokio::spawn(async move {
            let mut ended = pin!(follower.wait_for(child, stop, timeout));
            // One save at a time, and none after the end: the last one is the whole run.
            let end = loop {
                if let Some(record) = follower.runs.take_unsaved(&follower.run_id)
                    && let Err(error) = results.history.save(&project_id, &record).await
                {
                    warn!(%error, "a run that is happening is not in the history");
                }
                tokio::select! {
                    end = &mut ended => break end,
                    () = tokio::time::sleep(SAVE_EVERY) => {}
                }
            };
            drop(run_files);
            if let Some(answers) = answers {
                drain(answers).await;
            }
            let last_words = match complaints {
                Some(complaints) => drain(complaints).await,
                None => String::new(),
            };
            conclude(&follower, &results, project_id, end, &last_words).await;
        });
        Ok(snapshot)
    }

    async fn subscribe(
        &self,
        run_id: &AgentRunId,
    ) -> Result<Option<AgentRunSubscription>, PortError> {
        Ok(self.runs.subscribe(run_id))
    }

    async fn answer(
        &self,
        run_id: &AgentRunId,
        item_id: &str,
        answer: AgentRequestAnswer,
    ) -> Result<(), PortError> {
        let (_, _, voice) =
            self.runs.find(run_id).ok_or_else(|| PortError::missing("agent.run_not_found", ""))?;
        let kept = without_secrets(&self.redactor().await, &answer);
        let now = self.clock.unix_millis();
        let mut taken = Err(AgentRequestError::NotWaiting);
        self.runs.change(run_id, |record| match record.answer(item_id, kept, now) {
            Ok(item) => {
                taken = Ok(());
                vec![AgentRunEvent::Item(item)]
            }
            Err(error) => {
                taken = Err(error);
                Vec::new()
            }
        });
        taken.map_err(refused)?;
        voice.answer(item_id, &answer);
        self.register.tell(run_id).await;
        Ok(())
    }

    async fn stop(&self, run_id: &AgentRunId) -> Result<(), PortError> {
        if !self.runs.stop(run_id, self.clock.unix_millis()) {
            return Err(PortError::missing("agent.run_not_found", ""));
        }
        self.register.tell(run_id).await;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use std::time::Instant;

    use application::vault::ports::VaultSecretRedactionLiteral;
    use async_trait::async_trait;
    use domain::{
        AgentExecutionSettings, AgentItemState, AgentMemory, AgentRunOwner, AgentTask, CardId,
        PermissionCeiling, UsagePrivacySettings,
    };
    use tempfile::TempDir;

    use super::*;
    use crate::agent::{
        AgentDialogue, ClaudeCodeDialogue, ClaudeCodeReader, HeadlessInvocation, Monologue,
        ToolNames,
    };
    use crate::agent_run::{AgentRunEndsChannel, InMemoryAgentRunRegistry, SqliteAgentRunHistory};
    use crate::shared::database::Database;
    use crate::system::SystemClock;

    /// Runs a script of the shell, whatever the task, and reads it as Claude Code. A script that
    /// reads its input is a conversation.
    struct Script(&'static str);

    #[async_trait]
    impl AgentCommands for Script {
        async fn command_for(
            &self,
            _: &AgentTask,
            folder: &Path,
        ) -> Result<AgentCommand, PortError> {
            let tools = ToolNames::new(folder, vec![]);
            let args = vec!["-c".into(), self.0.into()];
            let (invocation, dialogue): (_, Box<dyn AgentDialogue>) = if self.0.contains("read ") {
                let ceiling = PermissionCeiling::ApprovalRequired;
                let dialogue =
                    ClaudeCodeDialogue::new(tools, "do it".to_owned(), Vec::new(), ceiling, 0.0);
                (HeadlessInvocation::talking(args), Box::new(dialogue))
            } else {
                let reader = Box::new(ClaudeCodeReader::new(tools));
                (HeadlessInvocation::with_args(args), Box::new(Monologue(reader)))
            };
            let program = if self.0.is_empty() { "/no/such/agent" } else { "sh" }.into();
            Ok(AgentCommand { program, invocation, dialogue })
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
        owner: AgentRunOwner,
        dir: TempDir,
    }

    impl Bench {
        fn new(script: &'static str) -> Self {
            Self::with_timeout(script, DEFAULT_EXECUTION_TIMEOUT)
        }

        fn with_timeout(script: &'static str, timeout: Duration) -> Self {
            let dir = TempDir::new().expect("dir");
            let registry: Arc<dyn AgentRunRegistry> = Arc::new(InMemoryAgentRunRegistry::new());
            let history: Arc<dyn AgentRunHistory> =
                Arc::new(SqliteAgentRunHistory::new(Database::in_dir(dir.path())));
            let results = AgentRunResults {
                registry: Arc::clone(&registry),
                history: Arc::clone(&history),
                outcome_applier: Arc::new(Doubles),
                ends: Arc::new(AgentRunEndsChannel::default()),
            };
            let executor = CliAgentRunExecutor::new(
                Arc::new(SystemClock),
                Arc::new(Script(script)),
                results,
                Arc::new(Doubles),
                Arc::new(Doubles),
            )
            .with_execution_timeout(timeout);
            let owner = AgentRunOwner::Card(CardId::new("card").expect("id"));
            let project = ProjectId::new("p1").expect("id");
            Self { executor, registry, history, project, owner, dir }
        }

        async fn start(&self) -> Result<AgentRunSnapshot, PortError> {
            let task = AgentTask {
                provider_slug: "claude_code".to_owned(),
                prompt: "do it".to_owned(),
                settings: AgentExecutionSettings::without_profile(PermissionCeiling::ReadOnly),
                mcp_servers: vec![],
                images: Vec::new(),
                memory: AgentMemory::None,
            };
            let run = NewAgentRun {
                id: self.executor.next_id()?,
                project_id: self.project.clone(),
                owner: self.owner.clone(),
                stage: None,
                working_directory: ".".to_owned(),
                task,
            };
            self.executor.start(run).await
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
        let active = bench.registry.active(&bench.project, &bench.owner).await;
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
        let active = bench.registry.active(&bench.project, &bench.owner).await;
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

    /// Asks for a command, tells what it heard, and ends when its input closes.
    const ASKS: &str = r#"read prompt
echo '{"type":"control_request","request_id":"r","request":{"subtype":"can_use_tool","tool_name":"Bash","tool_use_id":"t","input":{"command":"ls s3cret-value"}}}'
read answer
echo "heard $answer" >&2
case "$answer" in *'"allow"'*'ls s3cret-value'*) error=false;; *) error=true;; esac
echo '{"type":"user","message":{"content":[{"type":"tool_result","tool_use_id":"t","content":"a","is_error":'$error'}]}}'
echo '{"type":"result","is_error":false,"result":"Done","usage":{"input_tokens":1,"output_tokens":2}}'
read end; exit 0"#;

    impl Bench {
        /// Waits until the agent asks something.
        async fn until_it_waits(&self, run: &AgentRunSnapshot) {
            loop {
                let own = self.registry.get(&self.project, run.id()).await.expect("get");
                let own = own.expect("registered");
                assert_eq!(own.status(), AgentRunStatus::Running, "it ended without asking");
                if own.waits_for_person() {
                    return;
                }
                tokio::time::sleep(Duration::from_millis(10)).await;
            }
        }
    }

    #[tokio::test]
    async fn an_agent_waits_for_the_person_and_goes_on() {
        let bench = Bench::with_timeout(ASKS, Duration::from_millis(200));
        let run = bench.start().await.expect("start");
        assert!(run.takes_answers());
        bench.until_it_waits(&run).await;
        // Longer than it may work: the time of the person does not count.
        tokio::time::sleep(Duration::from_millis(500)).await;

        let answer = |item: &'static str, answer| bench.executor.answer(run.id(), item, answer);
        let error = answer("t", AgentRequestAnswer::LeaveToAgent).await.expect_err("no question");
        assert_eq!(error.message().0, "agent.request_answer_does_not_fit");
        let error = answer("x", AgentRequestAnswer::Deny).await.expect_err("no item");
        assert_eq!(error.message().0, "agent.request_not_waiting");

        let live = bench.executor.subscribe(run.id()).await.expect("live").expect("live");
        assert!(live.record.log.waits());
        answer("t", AgentRequestAnswer::AllowOnce).await.expect("taken");
        assert!(answer("t", AgentRequestAnswer::Deny).await.is_err());

        let (_, record) = bench.follow(&run).await;
        assert_eq!(record.failure, None, "{record:?}");
        assert_eq!(record.log.answer_text(), "Done");
        let item = &record.log.items[0];
        assert_eq!(item.state, AgentItemState::Completed);
        let request = item.request.as_ref().expect("kept in the history");
        assert_eq!(request.answer.as_ref().expect("answered").0, AgentRequestAnswer::AllowOnce);
        assert!(!record.raw.contains("s3cret"), "{}", record.raw);
        let own = bench.registry.get(&bench.project, run.id()).await.expect("get").expect("run");
        assert_eq!(own.status(), AgentRunStatus::Completed);
        assert!(!own.waits_for_person());
    }

    #[tokio::test]
    async fn a_run_that_waits_can_be_stopped() {
        let bench = Bench::new(ASKS);
        let run = bench.start().await.expect("start");
        bench.until_it_waits(&run).await;
        bench.executor.stop(run.id()).await.expect("stop");
        let own = bench.registry.get(&bench.project, run.id()).await.expect("get").expect("run");
        assert!(!own.waits_for_person());
        let (_, record) = bench.follow(&run).await;
        assert_eq!(record.log.items[0].state, AgentItemState::Interrupted);
        let late = bench.executor.answer(run.id(), "t", AgentRequestAnswer::Deny).await;
        assert_eq!(late.expect_err("ended").message().0, "agent.run_not_found");
    }

    #[tokio::test]
    async fn a_conversation_without_its_end_is_a_failure() {
        let bench = Bench::new("read prompt; exit 0");
        let run = bench.start().await.expect("start");
        let (_, record) = bench.follow(&run).await;
        assert_eq!(record.failure.expect("failure").code, "agent_run.told_failure");
    }

    #[tokio::test]
    async fn a_program_that_does_not_start_leaves_no_run() {
        let bench = Bench::new("");
        let error = bench.start().await.expect_err("no program");
        assert!(matches!(error, PortError::Agent(_)));
        let active = bench.registry.active(&bench.project, &bench.owner).await;
        assert!(active.expect("active").is_none());
    }

    #[tokio::test]
    async fn a_run_is_in_the_database_while_it_happens() {
        let bench = Bench::new("sleep 20");
        let run = bench.start().await.expect("start");
        let database = Database::in_dir(bench.dir.path());
        let kept = || {
            let conn = database.open().expect("open");
            let sql = "SELECT count(*) FROM agent_runs WHERE keeper IS NOT NULL";
            conn.query_row(sql, [], |row| row.get::<_, u32>(0)).expect("count")
        };
        let since = Instant::now();
        while kept() == 0 {
            assert!(since.elapsed() < Duration::from_secs(10), "nothing was saved");
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
        assert!(bench.history.list(&bench.project, &bench.owner).await.expect("list").is_empty());
        bench.executor.stop(run.id()).await.expect("stop");
        while bench.history.list(&bench.project, &bench.owner).await.expect("list").is_empty() {
            assert!(since.elapsed() < Duration::from_secs(20), "it did not end");
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
        assert_eq!(kept(), 0);
    }
}
