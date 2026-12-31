//! [`CliAgentRunExecutor`].

use std::path::{Path, PathBuf};
use std::pin::pin;
use std::process::{ExitStatus, Stdio};
use std::sync::Arc;
use std::time::Duration;

use application::activity::ports::ActivitySink;
use application::agent_run::ports::{
    AgentRunEnds, AgentRunExecutor, AgentRunHistory, AgentRunOutcome, AgentRunOutcomeApplier,
    AgentRunRegistry, AgentRunSubscription, CopyPreparation, NewAgentRun,
};
use application::project::ports::{AdditionalRootRepository, ProjectRepository};
use application::settings::ports::UsagePrivacySettingsRepository;
use application::shared::ports::{Clock, PortError, domain_unix_ms};
use application::shared::unique_entity_id::unique_entity_id;
use application::vault::ports::VaultSecretRedactionSourcePort;
use domain::{
    ActivityEventKind, AgentItemKind, AgentItemState, AgentOutputChange, AgentRequestAnswer,
    AgentRequestError, AgentRunEvent, AgentRunFailure, AgentRunId, AgentRunRecord,
    AgentRunSnapshot, AgentRunSnapshotParams, AgentRunStatus, AgentTask, ProjectId, ProjectPath,
    QuestionAnswer, SecretRedactor,
};
use tokio::io::{AsyncBufReadExt, AsyncRead, BufReader};
use tokio::process::{Child, Command};
use tokio::sync::{Mutex, oneshot};
use tokio::task::JoinHandle;
use tracing::warn;

use super::live_agent_runs::LiveAgentRuns;
use super::run_voice::{RunVoice, SpokenLines};
use crate::agent::{AgentCommand, AgentCommands, HeadlessInvocation, RunFiles, WorkEnd};

/// An agent that implements a card works for long; this only ends one that hangs. The time it
/// waits for a person does not count.
const DEFAULT_EXECUTION_TIMEOUT: Duration = Duration::from_hours(1);
/// A program that told the end of its work, and heard that nothing else comes, ends by itself.
const GOODBYE_TIMEOUT: Duration = Duration::from_secs(30);
/// Installing what a big project needs may take long.
const PREPARATION_TIMEOUT: Duration = Duration::from_mins(20);
/// End of what a command that prepares a folder wrote.
const MAX_PREPARATION_OUTPUT: usize = 16_000;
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
    preparation: Arc<dyn CopyPreparation>,
    execution_timeout: Duration,
    usage_privacy: Arc<dyn UsagePrivacySettingsRepository>,
    vault_redaction: Arc<dyn VaultSecretRedactionSourcePort>,
    mounts: Option<AgentRunMounts>,
}

/// Project roots and the activity bus of a run.
#[derive(Clone)]
pub struct AgentRunMounts {
    /// Registered projects, to find `.code/project.toml`.
    pub projects: Arc<dyn ProjectRepository>,
    /// Additional roots of the project.
    pub additional_roots: Arc<dyn AdditionalRootRepository>,
    /// Tells Mission Control that a run changed.
    pub activity: Arc<dyn ActivitySink>,
}

impl CliAgentRunExecutor {
    /// Starts what `commands` gives for each task.
    #[must_use]
    pub fn new(
        clock: Arc<dyn Clock>,
        commands: Arc<dyn AgentCommands>,
        results: AgentRunResults,
        preparation: Arc<dyn CopyPreparation>,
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
                activity: None,
            },
            runs,
            clock,
            commands,
            results,
            preparation,
            execution_timeout: DEFAULT_EXECUTION_TIMEOUT,
            usage_privacy,
            vault_redaction,
            mounts: None,
        }
    }

    /// Mounts additional roots and publishes activity.
    #[must_use]
    pub fn with_mounts(mut self, mounts: AgentRunMounts) -> Self {
        self.register.activity = Some(Arc::clone(&mounts.activity));
        self.mounts = Some(mounts);
        self
    }

    async fn with_additional_roots(
        &self,
        project_id: &ProjectId,
        mut task: AgentTask,
    ) -> AgentTask {
        let Some(mounts) = &self.mounts else {
            return task;
        };
        let Ok(Some(project)) = mounts.projects.find_by_id(project_id).await else {
            return task;
        };
        let Ok(path) = ProjectPath::new(project.path().as_str()) else {
            return task;
        };
        if let Ok(roots) = mounts.additional_roots.list(&path).await {
            let extra = std::mem::take(&mut task.additional_roots);
            task.additional_roots = roots;
            task.additional_roots.extend(extra);
        }
        task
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
    activity: Option<Arc<dyn ActivitySink>>,
}

impl Register {
    async fn tell(&self, run_id: &AgentRunId) {
        let published = {
            let _turn = self.turn.lock().await;
            if let Some((project_id, snapshot, _)) = self.runs.find(run_id) {
                let waiting = snapshot.waits_for_person();
                let running = snapshot.status() == AgentRunStatus::Running;
                let _ = self.registry.upsert(&project_id, snapshot).await;
                Some(if !running {
                    ActivityEventKind::RunFinished
                } else if waiting {
                    ActivityEventKind::NeedsYou
                } else {
                    ActivityEventKind::ActivityChanged
                })
            } else {
                None
            }
        };
        if let (Some(activity), Some(kind)) = (&self.activity, published) {
            let _ = activity.tell(kind).await;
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
            keep_end(&mut last, &format!("{line}\n"), MAX_LAST_WORDS);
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

    /// Runs what the folder needs, and then starts the program.
    async fn make_ready(
        &self,
        ready: Ready,
        stop: &mut oneshot::Receiver<()>,
    ) -> Result<StartedProgram, End> {
        let (commands, launch, preparation) = match ready {
            Ready::Now(program) => return Ok(program),
            Ready::After(commands, launch, preparation) => (commands, launch, preparation),
        };
        for (place, command) in commands.into_iter().enumerate() {
            self.prepare(&format!("preparation-{place}"), command, &launch, stop).await?;
        }
        preparation.done(&launch.folder).await;
        launch.start().map_err(|error| {
            warn!(%error, "the agent does not start");
            End::NotStarted
        })
    }

    /// Runs one command, in sight as the ones of the agent are.
    async fn prepare(
        &self,
        id: &str,
        command: String,
        launch: &Launch,
        stop: &mut oneshot::Receiver<()>,
    ) -> Result<(), End> {
        let kind = |exit_code| AgentItemKind::Command {
            command: self.redactor.redact(&command),
            exit_code,
        };
        let started =
            AgentOutputChange::Started { id: id.to_owned(), parent_id: None, kind: kind(None) };
        self.apply(vec![started]).await;
        let printed = Mutex::new(String::new());
        let status = match launch.before(&command).spawn() {
            Ok(mut child) => {
                let (output, errors) = (child.stdout.take(), child.stderr.take());
                let work = async {
                    tokio::join!(
                        self.print(id, output, &printed),
                        self.print(id, errors, &printed)
                    );
                    child.wait().await
                };
                // Leaving the command here stops it.
                tokio::select! {
                    biased;
                    Ok(()) = &mut *stop => return Err(End::Stopped),
                    status = work => status.ok().and_then(|own| own.code()),
                    () = tokio::time::sleep(PREPARATION_TIMEOUT) => {
                        return Err(End::TimedOut(PREPARATION_TIMEOUT));
                    }
                }
            }
            Err(_) => None,
        };
        let well = status == Some(0);
        let finished = AgentOutputChange::Finished {
            id: id.to_owned(),
            state: if well { AgentItemState::Completed } else { AgentItemState::Failed },
            kind: Some(kind(status)),
            output: printed.into_inner(),
        };
        self.apply(vec![finished]).await;
        if well { Ok(()) } else { Err(End::NotPrepared) }
    }

    /// Shows what a command writes while it runs, and keeps its end.
    async fn print(
        &self,
        id: &str,
        output: Option<impl AsyncRead + Unpin>,
        printed: &Mutex<String>,
    ) {
        let Some(output) = output else { return };
        let mut lines = Lines::new(output);
        while let Some(line) = lines.next().await {
            let text = format!("{}\n", self.redactor.redact(&line));
            keep_end(&mut *printed.lock().await, &text, MAX_PREPARATION_OUTPUT);
            let more = AgentOutputChange::Printed { id: id.to_owned(), text, whole: false };
            self.apply(vec![more]).await;
            self.runs.tell_printed(&self.run_id, |own| self.redactor.redact(own));
        }
    }

    /// Follows the program to its end. Gives how it ended, and its last words.
    async fn work(
        self: &Arc<Self>,
        program: StartedProgram,
        spoken: SpokenLines,
        stop: &mut oneshot::Receiver<()>,
        timeout: Duration,
    ) -> (End, String) {
        let StartedProgram { mut child, files } = program;
        // What is left open belongs to the conversation.
        if let Some(input) = child.stdin.take() {
            spoken.go_to(input);
        }
        let answers = child.stdout.take().map(|output| {
            let follower = Arc::clone(self);
            tokio::spawn(async move { follower.stdout(output).await })
        });
        let complaints = child.stderr.take().map(|output| {
            let follower = Arc::clone(self);
            tokio::spawn(async move { follower.stderr(output).await })
        });
        let end = self.wait_for(child, stop, timeout).await;
        drop(files);
        if let Some(answers) = answers {
            drain(answers).await;
        }
        let last_words = match complaints {
            Some(complaints) => drain(complaints).await,
            None => String::new(),
        };
        (end, last_words)
    }

    fn waits_for_person(&self) -> bool {
        self.runs.find(&self.run_id).is_some_and(|(_, run, _)| run.waits_for_person())
    }

    /// Waits for the program to end, to be stopped, or to take too long.
    async fn wait_for(
        &self,
        mut child: Child,
        stop: &mut oneshot::Receiver<()>,
        timeout: Duration,
    ) -> End {
        let look = (timeout / 20).clamp(Duration::from_millis(10), Duration::from_secs(1));
        let mut worked = Duration::ZERO;
        let end = loop {
            tokio::select! {
                biased;
                Ok(()) = &mut *stop => break None,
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

/// Adds text, and lets go of the first lines when it gets too long.
fn keep_end(kept: &mut String, text: &str, most: usize) {
    kept.push_str(text);
    while kept.len() > most
        && let Some(end) = kept[..kept.len() - 1].find('\n')
    {
        kept.drain(..=end);
    }
}

/// How to start the program of an agent.
struct Launch {
    program: PathBuf,
    invocation: HeadlessInvocation,
    folder: String,
}

/// The program of an agent, and the files that it reads while it works.
struct StartedProgram {
    child: Child,
    files: Option<RunFiles>,
}

/// What comes before the work of an agent.
enum Ready {
    /// The program already works.
    Now(StartedProgram),
    /// Its folder is new, and needs these commands.
    After(Vec<String>, Launch, Arc<dyn CopyPreparation>),
}

impl Launch {
    fn start(self) -> Result<StartedProgram, PortError> {
        let Self { program, invocation, folder } = self;
        let mut child = invocation
            .command(&program, &folder)
            .spawn()
            .map_err(|e| PortError::Agent(format!("failed to spawn {}: {e}", program.display())))?;
        let files = invocation.feed(&mut child);
        Ok(StartedProgram { child, files })
    }

    /// A command of the project in the same folder. It finds the programs that the agent does, but
    /// what else is in the environment of the agent is not for it.
    fn before(&self, command: &str) -> Command {
        let mut shell = Command::new("sh");
        shell
            .args(["-c", command])
            .envs(self.invocation.env.iter().filter(|(name, _)| name == "PATH").cloned())
            .current_dir(&self.folder)
            .kill_on_drop(true)
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        shell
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
    /// The person stopped the run before the program began.
    Stopped,
    /// A command that prepares the folder failed. It is in the run, with what it wrote.
    NotPrepared,
    /// The folder is ready and the program does not start.
    NotStarted,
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
        End::Stopped => return None,
        End::NotPrepared => return Some(AgentRunFailure::new("agent_run.not_prepared", "")),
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
        End::Exited(Err(_)) | End::NotStarted => AgentRunFailure::new("internal.agent", ""),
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
        let task = self.with_additional_roots(&project_id, task).await;
        let preparation = self.preparation.commands(&project_id, &working_directory).await?;
        let AgentCommand { program, invocation, dialogue } =
            self.commands.command_for(&task, Path::new(&working_directory)).await?;
        let redactor = self.redactor().await;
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
        let launch = Launch { program, invocation, folder: working_directory };
        // Without anything to do before, who asked hears at once that the program does not start.
        let ready = if preparation.is_empty() {
            Ready::Now(launch.start()?)
        } else {
            Ready::After(preparation, launch, Arc::clone(&self.preparation))
        };

        let (voice, spoken) = RunVoice::begin(dialogue);
        let voice = Arc::new(voice);
        let record = AgentRunRecord::new(snapshot.clone());
        let mut stop = self.runs.begin(project_id.clone(), record, Arc::clone(&voice));
        self.register.tell(&run_id).await;
        if let Some(mounts) = &self.mounts {
            let _ = mounts.activity.tell(ActivityEventKind::RunStarted).await;
        }

        let follower = Arc::new(Follower {
            run_id,
            runs: self.runs.clone(),
            register: self.register.clone(),
            voice,
            clock: Arc::clone(&self.clock),
            redactor,
        });
        let results = Arc::clone(&self.results);
        let timeout = self.execution_timeout;
        tokio::spawn(async move {
            let working = async {
                match follower.make_ready(ready, &mut stop).await {
                    Ok(program) => follower.work(program, spoken, &mut stop, timeout).await,
                    Err(end) => (end, String::new()),
                }
            };
            let mut working = pin!(working);
            // One save at a time, and none after the end: the last one is the whole run.
            let (end, last_words) = loop {
                if let Some(record) = follower.runs.take_unsaved(&follower.run_id)
                    && let Err(error) = results.history.save(&project_id, &record).await
                {
                    warn!(%error, "a run that is happening is not in the history");
                }
                tokio::select! {
                    end = &mut working => break end,
                    () = tokio::time::sleep(SAVE_EVERY) => {}
                }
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
        AdditionalRoot, AgentExecutionSettings, AgentMemory, AgentRunOwner, AgentTask, CardId,
        PermissionCeiling, Project, ProjectPath, UsagePrivacySettings,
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

    /// The commands are in a file of the folder.
    #[async_trait]
    impl CopyPreparation for Doubles {
        async fn commands(&self, _: &ProjectId, folder: &str) -> Result<Vec<String>, PortError> {
            let commands = std::fs::read_to_string(Path::new(folder).join("commands"));
            Ok(commands.unwrap_or_default().lines().map(ToOwned::to_owned).collect())
        }

        async fn done(&self, folder: &str) {
            std::fs::remove_file(Path::new(folder).join("commands")).expect("prepared");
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
                additional_roots: Vec::new(),
            };
            let run = NewAgentRun {
                id: self.executor.next_id()?,
                project_id: self.project.clone(),
                owner: self.owner.clone(),
                stage: None,
                working_directory: self.dir.path().to_string_lossy().into_owned(),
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
    async fn a_new_copy_is_prepared_before_the_agent_begins() {
        let bench = Bench::new("cat made; echo not json");
        let commands = "echo installing s3cret-value; echo two > made\necho late >&2; false";
        let wanted = bench.dir.path().join("commands");
        std::fs::write(&wanted, commands).expect("write");
        let run = bench.start().await.expect("start");
        let (events, record) = bench.follow(&run).await;
        let failure = AgentRunFailure::new("agent_run.not_prepared", "");
        assert_eq!(events.last(), Some(&AgentRunEvent::Failed(failure)), "{events:?}");
        let told: Vec<_> = record.log.items.iter().map(|own| (own.state, &*own.output)).collect();
        assert_eq!(told[1], (AgentItemState::Failed, "late\n"));
        assert!(told[0].1.starts_with("installing ") && !told[0].1.contains("s3cret"), "{told:?}");
        assert!(told.len() == 2 && !record.raw.contains("two"), "the agent did not begin");

        // The next one prepares it again.
        std::fs::write(&wanted, "echo again > made").expect("write");
        let run = bench.start().await.expect("start");
        let (events, record) = bench.follow(&run).await;
        assert_eq!(events.last(), Some(&AgentRunEvent::Completed), "{events:?}");
        assert_eq!(record.log.items[0].state, AgentItemState::Completed);
        assert!(record.raw.contains("again") && !wanted.exists());
    }

    #[tokio::test]
    async fn a_preparation_that_takes_long_can_be_stopped() {
        let bench = Bench::new("echo begun > begun");
        std::fs::write(bench.dir.path().join("commands"), "sleep 20").expect("write");
        let run = bench.start().await.expect("start");
        let begun = Instant::now();
        tokio::time::sleep(Duration::from_millis(100)).await;
        bench.executor.stop(run.id()).await.expect("stop");
        let (_, record) = bench.follow(&run).await;
        assert_eq!(record.snapshot.status(), AgentRunStatus::Stopped);
        assert!(begun.elapsed() < Duration::from_secs(5));
        assert!(!bench.dir.path().join("begun").exists());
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

    struct RecordRoots(Arc<std::sync::Mutex<Vec<(String, bool)>>>);

    #[async_trait]
    impl AgentCommands for RecordRoots {
        async fn command_for(
            &self,
            task: &AgentTask,
            folder: &Path,
        ) -> Result<AgentCommand, PortError> {
            let seen = task
                .additional_roots
                .iter()
                .map(|root| (root.path().to_owned(), root.read_only()))
                .collect();
            *self.0.lock().expect("lock") = seen;
            Script("true").command_for(task, folder).await
        }
    }

    struct OneProject(Project);

    #[async_trait]
    impl ProjectRepository for OneProject {
        async fn list(&self) -> Result<Vec<Project>, PortError> {
            Ok(vec![self.0.clone()])
        }

        async fn find_by_id(&self, id: &ProjectId) -> Result<Option<Project>, PortError> {
            Ok((id == self.0.id()).then(|| self.0.clone()))
        }

        async fn save(&self, _: &Project) -> Result<(), PortError> {
            Ok(())
        }

        async fn remove(&self, _: &ProjectId) -> Result<(), PortError> {
            Ok(())
        }
    }

    struct OneRoot(AdditionalRoot);

    #[async_trait]
    impl AdditionalRootRepository for OneRoot {
        async fn list(&self, _: &ProjectPath) -> Result<Vec<AdditionalRoot>, PortError> {
            Ok(vec![self.0.clone()])
        }

        async fn add(&self, _: &ProjectPath, _: &AdditionalRoot) -> Result<(), PortError> {
            Ok(())
        }

        async fn remove(
            &self,
            _: &ProjectPath,
            _: &domain::AdditionalRootId,
        ) -> Result<(), PortError> {
            Ok(())
        }
    }

    struct Quiet;

    #[async_trait]
    impl ActivitySink for Quiet {
        async fn tell(&self, _: ActivityEventKind) -> Result<(), PortError> {
            Ok(())
        }
    }

    #[tokio::test]
    async fn a_card_worktree_run_still_receives_additional_roots() {
        let dir = TempDir::new().expect("dir");
        let worktree = dir.path().join(".code/worktrees/card-de-1");
        std::fs::create_dir_all(&worktree).expect("worktree");
        let registry: Arc<dyn AgentRunRegistry> = Arc::new(InMemoryAgentRunRegistry::new());
        let history: Arc<dyn AgentRunHistory> =
            Arc::new(SqliteAgentRunHistory::new(Database::in_dir(dir.path())));
        let results = AgentRunResults {
            registry: Arc::clone(&registry),
            history,
            outcome_applier: Arc::new(Doubles),
            ends: Arc::new(AgentRunEndsChannel::default()),
        };
        let seen = Arc::new(std::sync::Mutex::new(Vec::new()));
        let project = Project::with_default_catalog(
            ProjectId::new("p1").expect("id"),
            domain::DisplayName::new("Demo").expect("name"),
            ProjectPath::new(dir.path().to_string_lossy().into_owned()).expect("path"),
        )
        .expect("project");
        let root = AdditionalRoot::new(
            domain::AdditionalRootId::new("docs").expect("id"),
            "Docs",
            "/docs",
            true,
            domain::OverlayMode::ReadOnlyMount,
        )
        .expect("root");
        let executor = CliAgentRunExecutor::new(
            Arc::new(SystemClock),
            Arc::new(RecordRoots(Arc::clone(&seen))),
            results,
            Arc::new(Doubles),
            Arc::new(Doubles),
            Arc::new(Doubles),
        )
        .with_mounts(AgentRunMounts {
            projects: Arc::new(OneProject(project)),
            additional_roots: Arc::new(OneRoot(root)),
            activity: Arc::new(Quiet),
        });
        let task = AgentTask {
            provider_slug: "claude_code".to_owned(),
            prompt: "do it".to_owned(),
            settings: AgentExecutionSettings::without_profile(PermissionCeiling::ReadOnly),
            mcp_servers: vec![],
            images: Vec::new(),
            memory: AgentMemory::None,
            additional_roots: Vec::new(),
        };
        let run = NewAgentRun {
            id: executor.next_id().expect("id"),
            project_id: ProjectId::new("p1").expect("id"),
            owner: AgentRunOwner::Card(CardId::new("card").expect("id")),
            stage: None,
            working_directory: worktree.to_string_lossy().into_owned(),
            task,
        };
        executor.start(run).await.expect("start");
        let mounted = seen.lock().expect("lock").clone();
        assert_eq!(mounted, vec![("/docs".to_owned(), true)]);
    }
}
