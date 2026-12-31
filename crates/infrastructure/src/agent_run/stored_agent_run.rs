//! What the history writes. The fields follow the domain: serde checks them when it compiles.

use application::agent_run::AgentRunSummary;
use domain::{
    AgentAsk, AgentItem, AgentItemKind, AgentItemState, AgentOutputLog, AgentRequest,
    AgentRequestAnswer, AgentRunFailure, AgentRunId, AgentRunOwner, AgentRunRecord,
    AgentRunSnapshot, AgentRunSnapshotParams, AgentRunStatus, AgentUsage, AskedOption,
    AskedQuestion, CardStage, ContextWindow, DiffLine, DiffLineKind, FileChange, FileChangeKind,
    PlanStep, PlanStepState, QuestionAnswer, RunAllowance, UsageLimit,
};
use serde::{Deserialize, Serialize};

/// Writes and reads a list of a type described by another.
macro_rules! list_of {
    ($module:ident, $own:ident, $described_by:literal) => {
        mod $module {
            use serde::{Deserialize, Deserializer, Serialize, Serializer};

            use super::*;

            pub(super) fn serialize<S: Serializer>(
                list: &[$own],
                serializer: S,
            ) -> Result<S::Ok, S::Error> {
                #[derive(Serialize)]
                struct One<'a>(#[serde(with = $described_by)] &'a $own);
                serializer.collect_seq(list.iter().map(One))
            }

            pub(super) fn deserialize<'de, D: Deserializer<'de>>(
                deserializer: D,
            ) -> Result<Vec<$own>, D::Error> {
                #[derive(Deserialize)]
                struct One(#[serde(with = $described_by)] $own);
                let list = Vec::<One>::deserialize(deserializer)?;
                Ok(list.into_iter().map(|one| one.0).collect())
            }
        }
    };
}

list_of!(files, FileChange, "StoredFileChange");
list_of!(lines, DiffLine, "StoredDiffLine");
list_of!(steps, PlanStep, "StoredPlanStep");
list_of!(questions, AskedQuestion, "StoredQuestion");
list_of!(options, AskedOption, "StoredOption");
list_of!(answers, QuestionAnswer, "StoredQuestionAnswer");

mod request {
    use serde::{Deserialize, Deserializer, Serialize, Serializer};

    use super::*;

    #[derive(Serialize, Deserialize)]
    struct Own {
        #[serde(with = "StoredAsk")]
        ask: AgentAsk,
        asked_at: u64,
        answer: Option<Answer>,
    }

    #[derive(Serialize, Deserialize)]
    struct Answer(#[serde(with = "StoredAnswer")] AgentRequestAnswer, u64);

    // The way serde calls it.
    #[allow(clippy::ref_option)]
    pub(super) fn serialize<S: Serializer>(
        request: &Option<AgentRequest>,
        serializer: S,
    ) -> Result<S::Ok, S::Error> {
        let own = request.clone().map(|own| Own {
            ask: own.ask,
            asked_at: own.asked_at_unix_ms,
            answer: own.answer.map(|(answer, at)| Answer(answer, at)),
        });
        own.serialize(serializer)
    }

    pub(super) fn deserialize<'de, D: Deserializer<'de>>(
        deserializer: D,
    ) -> Result<Option<AgentRequest>, D::Error> {
        let own = Option::<Own>::deserialize(deserializer)?;
        Ok(own.map(|own| AgentRequest {
            ask: own.ask,
            asked_at_unix_ms: own.asked_at,
            answer: own.answer.map(|Answer(answer, at)| (answer, at)),
        }))
    }
}

/// A run in a list. Its owner is in a column of its own.
#[derive(Serialize, Deserialize)]
pub(super) struct StoredSummary {
    id: String,
    stage: Option<String>,
    provider: String,
    status: String,
    started_at: u64,
    finished_at: Option<u64>,
    #[serde(with = "StoredUsage")]
    usage: AgentUsage,
    /// Runs kept before it was told have none.
    #[serde(default)]
    context: Option<StoredContext>,
    model: Option<String>,
    /// Runs kept before it was counted have none.
    #[serde(default)]
    actions: u32,
    changed_files: u32,
    failure: Option<(String, String)>,
}

/// Tokens in the memory of the model.
#[derive(Serialize, Deserialize)]
struct StoredContext {
    began: u64,
    used: u64,
    size: Option<u64>,
}

/// The rest of a run.
#[derive(Serialize, Deserialize)]
pub(super) struct StoredWork {
    limited: bool,
    limit_resets_at: Option<u64>,
    answer: Option<String>,
}

/// One item of a run.
#[derive(Serialize, Deserialize)]
#[serde(transparent)]
pub(super) struct StoredItemRow(#[serde(with = "StoredItem")] AgentItem);

/// The parts of a run that are kept beside it.
pub(super) struct StoredPieces {
    pub(super) items: Vec<StoredItemRow>,
    pub(super) raw: String,
}

impl StoredSummary {
    pub(super) fn new(summary: AgentRunSummary) -> Self {
        let run = &summary.snapshot;
        Self {
            id: run.id().as_str().to_owned(),
            stage: run.stage().map(|stage| stage.as_str().to_owned()),
            provider: run.provider_slug().to_owned(),
            status: run.status().as_str().to_owned(),
            started_at: run.started_at_unix_ms(),
            finished_at: run.finished_at_unix_ms(),
            usage: summary.usage,
            context: summary.context.map(|own| StoredContext {
                began: own.began_tokens,
                used: own.used_tokens,
                size: own.size_tokens,
            }),
            model: summary.model,
            actions: summary.actions,
            changed_files: summary.changed_files,
            failure: summary.failure.map(|failure| (failure.code, failure.subject)),
        }
    }

    /// Nothing when a value is not valid anymore.
    pub(super) fn restore(self, owner: AgentRunOwner) -> Option<AgentRunSummary> {
        Some(AgentRunSummary {
            snapshot: AgentRunSnapshot::from_params(AgentRunSnapshotParams {
                id: AgentRunId::new(self.id).ok()?,
                owner,
                stage: match self.stage {
                    Some(stage) => Some(CardStage::from_str_token(&stage)?),
                    None => None,
                },
                provider_slug: self.provider,
                status: AgentRunStatus::from_str_token(&self.status)?,
                // Nobody answers a run that ended.
                takes_answers: false,
                started_at_unix_ms: self.started_at,
                finished_at_unix_ms: self.finished_at,
            }),
            usage: self.usage,
            context: self.context.map(|own| ContextWindow {
                began_tokens: own.began,
                used_tokens: own.used,
                size_tokens: own.size,
            }),
            model: self.model,
            actions: self.actions,
            changed_files: self.changed_files,
            failure: self.failure.map(|(code, subject)| AgentRunFailure { code, subject }),
        })
    }
}

impl StoredItemRow {
    pub(super) const fn new(item: AgentItem) -> Self {
        Self(item)
    }
}

impl StoredWork {
    pub(super) fn new(record: &AgentRunRecord) -> Self {
        Self {
            limited: record.log.limit.is_some(),
            limit_resets_at: record.log.limit.and_then(|limit| limit.resets_at_unix_ms),
            answer: record.log.answer.clone(),
        }
    }

    pub(super) fn restore(self, summary: AgentRunSummary, pieces: StoredPieces) -> AgentRunRecord {
        let limit = UsageLimit { resets_at_unix_ms: self.limit_resets_at };
        let opened_at = summary.snapshot.started_at_unix_ms();
        AgentRunRecord {
            snapshot: summary.snapshot,
            log: AgentOutputLog {
                items: pieces.items.into_iter().map(|row| row.0).collect(),
                usage: summary.usage,
                context: summary.context,
                // Whoever goes on with the session keeps it.
                session: None,
                limit: self.limited.then_some(limit),
                model: summary.model,
                answer: self.answer,
                printed: Vec::new(),
                opened_at: Some(opened_at),
            },
            raw: pieces.raw,
            raw_start: 0,
            failure: summary.failure,
        }
    }
}

#[derive(Serialize, Deserialize)]
#[serde(remote = "AgentUsage")]
struct StoredUsage {
    input_tokens: Option<u64>,
    cached_input_tokens: Option<u64>,
    output_tokens: Option<u64>,
    reasoning_tokens: Option<u64>,
    cost_usd: Option<f64>,
    is_final: bool,
}

#[derive(Serialize, Deserialize)]
#[serde(remote = "AgentItem")]
struct StoredItem {
    id: String,
    parent_id: Option<String>,
    #[serde(with = "StoredItemKind")]
    kind: AgentItemKind,
    #[serde(with = "StoredItemState")]
    state: AgentItemState,
    output: String,
    #[serde(default, with = "request")]
    request: Option<AgentRequest>,
    started_at_unix_ms: u64,
    finished_at_unix_ms: Option<u64>,
}

#[derive(Serialize, Deserialize)]
#[serde(remote = "AgentItemState", rename_all = "snake_case")]
enum StoredItemState {
    InProgress,
    Completed,
    Failed,
    Declined,
    Interrupted,
}

#[derive(Serialize, Deserialize)]
#[serde(remote = "AgentItemKind", rename_all = "snake_case")]
enum StoredItemKind {
    Message {
        text: String,
    },
    Reasoning {
        text: String,
    },
    Plan {
        #[serde(with = "steps")]
        steps: Vec<PlanStep>,
    },
    Command {
        command: String,
        exit_code: Option<i32>,
    },
    FileChange {
        #[serde(with = "files")]
        files: Vec<FileChange>,
    },
    FileRead {
        path: String,
    },
    Search {
        query: String,
    },
    Web {
        query: String,
    },
    McpTool {
        server: String,
        tool: String,
        #[serde(default)]
        query: String,
    },
    Subagent {
        task: String,
    },
    Tool {
        name: String,
        subject: String,
    },
    Question {
        texts: Vec<String>,
    },
    ContextCompaction {
        before: Option<u64>,
        after: Option<u64>,
    },
    Error {
        message: String,
    },
    Unknown {
        line: String,
    },
}

#[derive(Serialize, Deserialize)]
#[serde(remote = "FileChange")]
struct StoredFileChange {
    path: String,
    #[serde(with = "StoredFileChangeKind")]
    kind: FileChangeKind,
    added: Option<u32>,
    removed: Option<u32>,
    #[serde(with = "lines")]
    lines: Vec<DiffLine>,
}

#[derive(Serialize, Deserialize)]
#[serde(remote = "FileChangeKind", rename_all = "snake_case")]
enum StoredFileChangeKind {
    Created,
    Modified,
    Deleted,
}

#[derive(Serialize, Deserialize)]
#[serde(remote = "DiffLine")]
struct StoredDiffLine {
    #[serde(with = "StoredDiffLineKind")]
    kind: DiffLineKind,
    number: Option<u32>,
    text: String,
}

#[derive(Serialize, Deserialize)]
#[serde(remote = "DiffLineKind", rename_all = "snake_case")]
enum StoredDiffLineKind {
    Context,
    Added,
    Removed,
}

#[derive(Serialize, Deserialize)]
#[serde(remote = "PlanStep")]
struct StoredPlanStep {
    text: String,
    #[serde(with = "StoredPlanStepState")]
    state: PlanStepState,
}

#[derive(Serialize, Deserialize)]
#[serde(remote = "PlanStepState", rename_all = "snake_case")]
enum StoredPlanStepState {
    Pending,
    InProgress,
    Completed,
}

#[derive(Serialize, Deserialize)]
#[serde(remote = "AgentAsk", rename_all = "snake_case")]
enum StoredAsk {
    Permission {
        reason: String,
        #[serde(with = "StoredRunAllowance")]
        for_run: RunAllowance,
    },
    Questions(#[serde(with = "questions")] Vec<AskedQuestion>),
}

#[derive(Serialize, Deserialize)]
#[serde(remote = "RunAllowance", rename_all = "snake_case")]
enum StoredRunAllowance {
    None,
    SameAction,
    EveryFileChange,
    Matching(Vec<String>),
}

#[derive(Serialize, Deserialize)]
#[serde(remote = "AskedQuestion")]
struct StoredQuestion {
    id: String,
    text: String,
    #[serde(with = "options")]
    options: Vec<AskedOption>,
    picks_many: bool,
}

#[derive(Serialize, Deserialize)]
#[serde(remote = "AskedOption")]
struct StoredOption {
    label: String,
    description: String,
}

#[derive(Serialize, Deserialize)]
#[serde(remote = "AgentRequestAnswer", rename_all = "snake_case")]
enum StoredAnswer {
    AllowOnce,
    AllowForRun,
    Deny,
    Answer(#[serde(with = "answers")] Vec<QuestionAnswer>),
    LeaveToAgent,
}

#[derive(Serialize, Deserialize)]
#[serde(remote = "QuestionAnswer")]
struct StoredQuestionAnswer {
    question_id: String,
    words: Vec<String>,
}
