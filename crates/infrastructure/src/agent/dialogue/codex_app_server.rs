//! Codex: `codex app-server`, JSON-RPC over standard input and output.

use std::collections::HashMap;

use domain::{
    AgentAsk, AgentItemKind, AgentItemState, AgentMemory, AgentOutputChange, AgentRequestAnswer,
    PermissionCeiling, ResumedSession, RunAllowance, SessionAsk,
};
use serde_json::{Map, Value, json};

use super::{AgentDialogue, Heard, WorkEnd};
use crate::agent::output::{AgentOutputReader, CodexReader, ToolNames, questions, without_shell};

const INITIALIZE: u64 = 1;
const START_THREAD: u64 = 2;
const START_TURN: u64 = 3;
const RESUME_THREAD: u64 = 4;
/// JSON-RPC: this side does not know the method.
const UNKNOWN_METHOD: i32 = -32_601;
/// What the agent hears when the person has no preference.
const LEFT_TO_AGENT: &str = "Decide for me: go on with what you recommend.";
/// Pieces of what comes whole a moment later.
const PIECES: [&str; 5] = [
    "item/agentMessage/delta",
    "item/plan/delta",
    "item/reasoning/summaryTextDelta",
    "item/reasoning/textDelta",
    "item/fileChange/outputDelta",
];

/// What the thread of a run needs to know.
pub struct CodexThread {
    pub folder: String,
    pub prompt: String,
    /// Where the pictures are: the server reads them.
    pub images: Vec<String>,
    pub model: Option<String>,
    pub instructions: Option<String>,
    pub ceiling: PermissionCeiling,
    pub memory: AgentMemory,
}

struct Waiting {
    request_id: Value,
    /// Empty when it asks for a permission.
    questions: Vec<String>,
}

pub struct CodexAppServerDialogue {
    reader: CodexReader,
    thread: CodexThread,
    /// The request behind each item that waits.
    waiting: HashMap<String, Waiting>,
    /// Questions that were answered, until the server says that it heard.
    answered: Vec<(Value, String)>,
}

impl CodexAppServerDialogue {
    pub fn new(tools: ToolNames, thread: CodexThread) -> Self {
        Self {
            reader: CodexReader::new(tools),
            thread,
            waiting: HashMap::new(),
            answered: Vec::new(),
        }
    }

    /// The sandbox does what it can alone; the policy says when to ask for more.
    fn thread(&self) -> Value {
        let (sandbox, policy) = match self.thread.ceiling {
            PermissionCeiling::ReadOnly => ("read-only", "never"),
            PermissionCeiling::WorkspaceWrite => ("workspace-write", "on-request"),
            PermissionCeiling::ApprovalRequired => ("read-only", "untrusted"),
        };
        json!({
            "cwd": self.thread.folder,
            "sandbox": sandbox,
            "approvalPolicy": policy,
            "model": self.thread.model,
            "developerInstructions": self.thread.instructions,
        })
    }

    fn start_thread(&self) -> String {
        let mut thread = self.thread();
        thread["ephemeral"] = json!(self.thread.memory == AgentMemory::None);
        request(START_THREAD, "thread/start", &thread)
    }

    fn resume_thread(&self, session: &ResumedSession) -> String {
        let mut thread = self.thread();
        thread["threadId"] = json!(session.id);
        thread["excludeTurns"] = json!(true);
        request(RESUME_THREAD, "thread/resume", &thread)
    }

    fn turn(&self, thread_id: &Value, words: &str) -> Value {
        let images = self.thread.images.iter();
        let images = images.map(|path| json!({ "type": "localImage", "path": path }));
        let words = json!({ "type": "text", "text": words });
        json!({ "threadId": thread_id, "input": images.chain([words]).collect::<Vec<_>>() })
    }

    /// The thread is there: it hears what it is for.
    fn go_on(&self, thread_id: &Value) -> Heard {
        let say = match &self.thread.memory {
            AgentMemory::GoOn(ResumedSession { ask: SessionAsk::SumUp, .. }) => {
                request(START_TURN, "thread/compact/start", &json!({ "threadId": thread_id }))
            }
            AgentMemory::GoOn(ResumedSession { ask: SessionAsk::Say(news), .. }) => {
                request(START_TURN, "turn/start", &self.turn(thread_id, news))
            }
            AgentMemory::None | AgentMemory::Begin => {
                request(START_TURN, "turn/start", &self.turn(thread_id, &self.thread.prompt))
            }
        };
        let kept = self.thread.memory != AgentMemory::None;
        let id = thread_id.as_str().filter(|_| kept).map(str::to_owned);
        let session = id.map(|id| AgentOutputChange::Session { id, sums_up: true });
        Heard { changes: session.into_iter().collect(), say: vec![say], over: None }
    }

    /// An answer to something this side asked for.
    fn answered(&mut self, id: u64, message: &Value, shown: &Value) -> Heard {
        if message["error"].is_object() {
            // The CLI does not have the thread anymore: everything begins again.
            if id == RESUME_THREAD
                && !matches!(
                    self.thread.memory,
                    AgentMemory::GoOn(ResumedSession { ask: SessionAsk::SumUp, .. })
                )
            {
                self.thread.memory = AgentMemory::Begin;
                return Heard { say: vec![self.start_thread()], ..Heard::default() };
            }
            let changes = vec![self.reader.failure(&shown["error"])];
            return Heard { changes, over: Some(WorkEnd::Failed), say: Vec::new() };
        }
        match id {
            INITIALIZE => {
                let thread = match &self.thread.memory {
                    AgentMemory::GoOn(session) => self.resume_thread(session),
                    AgentMemory::None | AgentMemory::Begin => self.start_thread(),
                };
                let say = vec![json!({ "method": "initialized" }).to_string(), thread];
                Heard { say, ..Heard::default() }
            }
            START_THREAD | RESUME_THREAD => self.go_on(&message["result"]["thread"]["id"]),
            _ => Heard::default(),
        }
    }

    /// The server wants something from this side.
    fn requested(&mut self, method: &str, id: &Value, params: &Value) -> Heard {
        let refused = |answer: Value| Heard { say: vec![reply(id, &answer)], ..Heard::default() };
        let reason = params["reason"].as_str().unwrap_or_default().to_owned();
        let (kind, ask) = match method {
            "item/commandExecution/requestApproval" | "item/fileChange/requestApproval"
                if self.thread.ceiling == PermissionCeiling::ReadOnly =>
            {
                return refused(json!({ "decision": "decline" }));
            }
            "item/commandExecution/requestApproval" => {
                // Without a command it is about a place on the network.
                let host = params["networkApprovalContext"]["host"].as_str().unwrap_or_default();
                let kind = params["command"].as_str().map_or_else(
                    || AgentItemKind::Web { query: host.to_owned() },
                    |own| AgentItemKind::Command { command: without_shell(own), exit_code: None },
                );
                (kind, permission(reason))
            }
            "item/fileChange/requestApproval" => {
                (AgentItemKind::FileChange { files: Vec::new() }, permission(reason))
            }
            "item/tool/requestUserInput" => {
                let secret = |own: &Value| own["isSecret"].as_bool().unwrap_or(false);
                let own = params["questions"].as_array();
                // What a person answers is kept with the run, so no secret is asked.
                if own.is_some_and(|own| own.iter().any(secret)) {
                    return refused(json!({ "answers": {} }));
                }
                let questions = questions(params);
                let texts = questions.iter().map(|own| own.text.clone()).collect();
                (AgentItemKind::Question { texts }, AgentAsk::Questions(questions))
            }
            // More permissions for the turn, or a form of an MCP server.
            "item/permissions/requestApproval" => return refused(json!({ "permissions": {} })),
            "mcpServer/elicitation/request" => return refused(json!({ "action": "decline" })),
            _ => {
                let error = json!({ "code": UNKNOWN_METHOD, "message": "not supported" });
                let say = vec![json!({ "id": id, "error": error }).to_string()];
                return Heard { say, ..Heard::default() };
            }
        };
        let item_id = params["itemId"].as_str().unwrap_or_default().to_owned();
        let questions = match &ask {
            AgentAsk::Questions(own) => own.iter().map(|own| own.id.clone()).collect(),
            AgentAsk::Permission { .. } => Vec::new(),
        };
        self.waiting.insert(item_id.clone(), Waiting { request_id: id.clone(), questions });
        vec![AgentOutputChange::Asked { id: item_id, kind, ask }].into()
    }

    /// The server does not wait anymore: it heard the answer, or something else answered.
    fn resolved(&mut self, request_id: &Value) -> Heard {
        if let Some(place) = self.answered.iter().position(|(id, _)| id == request_id) {
            // A question has no other end.
            return vec![AgentOutputChange::Finished {
                id: self.answered.swap_remove(place).1,
                state: AgentItemState::Completed,
                kind: None,
                output: String::new(),
            }]
            .into();
        }
        let own = self.waiting.iter().find(|(_, waiting)| waiting.request_id == *request_id);
        let Some(id) = own.map(|(id, _)| id.clone()) else { return Heard::default() };
        self.waiting.remove(&id);
        vec![AgentOutputChange::Withdrawn { id }].into()
    }
}

impl AgentDialogue for CodexAppServerDialogue {
    fn takes_answers(&self) -> bool {
        true
    }

    fn open(&mut self) -> Vec<String> {
        let client = json!({
            "name": "code_studio",
            "title": "Code Studio",
            "version": env!("CARGO_PKG_VERSION"),
        });
        let hello = json!({
            "clientInfo": client,
            "capabilities": { "optOutNotificationMethods": PIECES },
        });
        vec![request(INITIALIZE, "initialize", &hello)]
    }

    fn hear(&mut self, raw: &str, shown: &str) -> Heard {
        let message: Value = serde_json::from_str(raw).unwrap_or_default();
        let method = message["method"].as_str().unwrap_or_default();
        let shown_message = || serde_json::from_str::<Value>(shown).unwrap_or_default();
        if method.is_empty()
            && let Some(id) = message["id"].as_u64()
        {
            let mut heard = self.answered(id, &message, &shown_message());
            heard.changes.extend(self.reader.read(shown));
            return heard;
        }
        if !method.is_empty() && !message["id"].is_null() {
            return self.requested(method, &message["id"], &shown_message()["params"]);
        }
        if method == "serverRequest/resolved" {
            return self.resolved(&message["params"]["requestId"]);
        }
        let mut heard = Heard::from(self.reader.read(shown));
        if method == "turn/completed" {
            let done = message["params"]["turn"]["status"] == json!("completed");
            heard.over = Some(if done { WorkEnd::Done } else { WorkEnd::Failed });
        }
        heard
    }

    fn answer(&mut self, item_id: &str, answer: &AgentRequestAnswer) -> Vec<String> {
        let Some(waiting) = self.waiting.remove(item_id) else { return Vec::new() };
        let Waiting { request_id: id, questions } = waiting;
        if !questions.is_empty() {
            self.answered.push((id.clone(), item_id.to_owned()));
        }
        let result = match answer {
            AgentRequestAnswer::AllowOnce => json!({ "decision": "accept" }),
            AgentRequestAnswer::AllowForRun => json!({ "decision": "acceptForSession" }),
            AgentRequestAnswer::Deny => json!({ "decision": "decline" }),
            AgentRequestAnswer::Answer(answers) => {
                let own = answers
                    .iter()
                    .map(|own| (own.question_id.clone(), json!({ "answers": own.words })));
                json!({ "answers": own.collect::<Map<_, _>>() })
            }
            AgentRequestAnswer::LeaveToAgent => {
                let own =
                    questions.into_iter().map(|id| (id, json!({ "answers": [LEFT_TO_AGENT] })));
                json!({ "answers": own.collect::<Map<_, _>>() })
            }
        };
        vec![reply(&id, &result)]
    }

    fn end(&mut self) -> Vec<AgentOutputChange> {
        self.reader.end()
    }
}

fn permission(reason: String) -> AgentAsk {
    AgentAsk::Permission { reason, for_run: RunAllowance::SameAction }
}

fn request(id: u64, method: &str, params: &Value) -> String {
    json!({ "id": id, "method": method, "params": params }).to_string()
}

fn reply(id: &Value, result: &Value) -> String {
    json!({ "id": id, "result": result }).to_string()
}
