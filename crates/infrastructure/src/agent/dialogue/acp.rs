//! Agent Client Protocol: JSON-RPC over standard input and output, the same for many CLIs.

use std::collections::{HashMap, HashSet};
use std::path::{Component, Path};

use domain::{
    AgentAsk, AgentItemKind, AgentMemory, AgentOutputChange, AgentRequestAnswer, PermissionCeiling,
    ResumedSession, RunAllowance, SessionAsk,
};
use serde_json::{Value, json};

use super::{AgentDialogue, Heard, SeenImage, WorkEnd, cost_usd};
use crate::agent::output::{AcpReader, ToolNames};

const PROTOCOL_VERSION: u32 = 1;
const INITIALIZE: u64 = 1;
const NEW_SESSION: u64 = 2;
const PROMPT: u64 = 3;
const LOAD_SESSION: u64 = 4;
/// JSON-RPC: this side does not know the method.
const UNKNOWN_METHOD: i32 = -32_601;
/// Tools of the CLIs that change nothing outside the conversation, but ask like the others.
const HARMLESS: [&str; 2] = ["write_todos", "update_topic"];

/// What the session of a run needs to know. The CLI got the rest when it started.
pub struct AcpSession {
    pub folder: String,
    pub prompt: String,
    pub images: Vec<SeenImage>,
    pub ceiling: PermissionCeiling,
    pub memory: AgentMemory,
}

/// A request that waits, and what the CLI takes as an answer.
struct Waiting {
    request_id: Value,
    options: Value,
}

pub struct AcpDialogue {
    reader: AcpReader,
    session: AcpSession,
    waiting: HashMap<String, Waiting>,
    /// Items that a person, or the ceiling, refused.
    refused: HashSet<String>,
    /// The CLI tells everything that the session already did before it goes on.
    remembering: bool,
}

impl AcpDialogue {
    pub fn new(tools: ToolNames, session: AcpSession) -> Self {
        Self {
            reader: AcpReader::new(tools),
            session,
            waiting: HashMap::new(),
            refused: HashSet::new(),
            remembering: false,
        }
    }

    fn new_session(&self) -> Heard {
        let session = json!({ "cwd": self.session.folder, "mcpServers": [] });
        Heard { say: vec![request(NEW_SESSION, "session/new", &session)], ..Heard::default() }
    }

    /// Goes on with the session that the CLI keeps, if it has one and knows how to.
    fn begin(&mut self, capabilities: &Value) -> Heard {
        let AgentMemory::GoOn(own) = &self.session.memory else { return self.new_session() };
        if capabilities["loadSession"] != json!(true) {
            self.session.memory = AgentMemory::Begin;
            return self.new_session();
        }
        let session = json!({ "sessionId": own.id, "cwd": self.session.folder, "mcpServers": [] });
        self.remembering = true;
        Heard { say: vec![request(LOAD_SESSION, "session/load", &session)], ..Heard::default() }
    }

    /// The session is there: it hears what it is for.
    fn go_on(&self, session_id: &Value, shown: &Value) -> Heard {
        let words = match &self.session.memory {
            AgentMemory::GoOn(ResumedSession { ask: SessionAsk::Say(news), .. }) => news,
            _ => &self.session.prompt,
        };
        let images =
            self.session.images.iter().map(
                |own| json!({ "type": "image", "mimeType": own.media_type, "data": own.data }),
            );
        let words = json!({ "type": "text", "text": words });
        let prompt = json!({
            "sessionId": session_id,
            "prompt": images.chain([words]).collect::<Vec<_>>(),
        });
        let mut changes = AcpReader::session(shown);
        if self.session.memory != AgentMemory::None
            && let Some(id) = session_id.as_str()
        {
            changes.push(AgentOutputChange::Session { id: id.to_owned(), sums_up: false });
        }
        Heard { changes, say: vec![request(PROMPT, "session/prompt", &prompt)], over: None }
    }

    /// An answer to something this side asked for.
    fn answered(&mut self, id: u64, message: &Value, shown: &Value) -> Heard {
        if message["error"].is_object() {
            // The CLI does not have the session anymore: everything begins again.
            if id == LOAD_SESSION {
                self.remembering = false;
                self.session.memory = AgentMemory::Begin;
                return self.new_session();
            }
            let changes = vec![self.reader.failure(&shown["error"])];
            return Heard { changes, over: Some(WorkEnd::Failed), say: Vec::new() };
        }
        let (result, shown) = (&message["result"], &shown["result"]);
        match id {
            INITIALIZE => self.begin(&result["agentCapabilities"]),
            NEW_SESSION => self.go_on(&result["sessionId"], shown),
            LOAD_SESSION => {
                self.remembering = false;
                let AgentMemory::GoOn(own) = &self.session.memory else { return Heard::default() };
                self.reader.after(cost_usd(own));
                self.go_on(&json!(own.id), shown)
            }
            PROMPT => {
                let done = result["stopReason"] == json!("end_turn");
                Heard {
                    changes: self.reader.turn(shown),
                    say: Vec::new(),
                    over: Some(if done { WorkEnd::Done } else { WorkEnd::Failed }),
                }
            }
            _ => Heard::default(),
        }
    }

    /// The CLI wants something from this side.
    fn requested(&mut self, method: &str, id: &Value, params: &Value, shown: &Value) -> Heard {
        let say = match method {
            "session/request_permission" => return self.permission(id, params, shown),
            "elicitation/create" => reply(id, &json!({ "action": "decline" })),
            _ => {
                let error = json!({ "code": UNKNOWN_METHOD, "message": "not supported" });
                json!({ "jsonrpc": "2.0", "id": id, "error": error }).to_string()
            }
        };
        Heard { say: vec![say], ..Heard::default() }
    }

    fn permission(&mut self, id: &Value, params: &Value, shown: &Value) -> Heard {
        let call = &params["toolCall"];
        let item_id = call["toolCallId"].as_str().unwrap_or_default().to_owned();
        let options = params["options"].clone();
        let (name, kind) = self.reader.asked(&shown["toolCall"]);
        if let Some(answer) = self.decided(&name, call) {
            if answer == AgentRequestAnswer::Deny {
                self.refused.insert(item_id);
            }
            let say = vec![reply(id, &outcome(&options, &answer))];
            return Heard { say, ..Heard::default() };
        }
        // Only a change of files has the same meaning in every CLI when it is allowed for good.
        // For the rest each one stretches it to other actions without saying which.
        let changes_files = matches!(kind, AgentItemKind::FileChange { .. });
        let for_run = if changes_files && option(&options, "allow_always").is_some() {
            RunAllowance::EveryFileChange
        } else {
            RunAllowance::None
        };
        // Set when it is about places, and not about the action itself.
        let places = shown["toolCall"]["rawInput"]["patterns"].as_array();
        let places = places.into_iter().flatten().filter_map(Value::as_str);
        let reason = places.collect::<Vec<_>>().join(", ");
        self.waiting.insert(item_id.clone(), Waiting { request_id: id.clone(), options });
        let ask = AgentAsk::Permission { reason, for_run };
        vec![AgentOutputChange::Asked { id: item_id, kind, ask }].into()
    }

    /// What needs no person, because the ceiling already says it.
    fn decided(&self, name: &str, call: &Value) -> Option<AgentRequestAnswer> {
        if HARMLESS.contains(&name) {
            return Some(AgentRequestAnswer::AllowOnce);
        }
        match self.session.ceiling {
            PermissionCeiling::ReadOnly => Some(AgentRequestAnswer::Deny),
            // Gemini asks for each change in a folder that it was not told to trust.
            PermissionCeiling::WorkspaceWrite if self.changes_the_project(call) => {
                Some(AgentRequestAnswer::AllowOnce)
            }
            PermissionCeiling::WorkspaceWrite | PermissionCeiling::ApprovalRequired => None,
        }
    }

    fn changes_the_project(&self, call: &Value) -> bool {
        let own = |place: &Value| {
            let path = Path::new(place["path"].as_str().unwrap_or_default());
            let climbs = path.components().any(|part| part == Component::ParentDir);
            !climbs && path.starts_with(&self.session.folder)
        };
        let places = call["locations"].as_array().filter(|places| !places.is_empty());
        call["kind"] == json!("edit") && places.is_some_and(|places| places.iter().all(own))
    }
}

impl AgentDialogue for AcpDialogue {
    fn takes_answers(&self) -> bool {
        true
    }

    fn open(&mut self) -> Vec<String> {
        let client = json!({
            "name": "code_studio",
            "title": "Code Studio",
            "version": env!("CARGO_PKG_VERSION"),
        });
        // The CLI reads, writes and runs by itself: the project is on the same computer.
        let files = json!({ "readTextFile": false, "writeTextFile": false });
        let hello = json!({
            "protocolVersion": PROTOCOL_VERSION,
            "clientInfo": client,
            "clientCapabilities": { "fs": files, "terminal": false },
        });
        vec![request(INITIALIZE, "initialize", &hello)]
    }

    fn hear(&mut self, raw: &str, shown: &str) -> Heard {
        let message: Value = serde_json::from_str(raw).unwrap_or_default();
        let shown_message: Value = serde_json::from_str(shown).unwrap_or_default();
        let method = message["method"].as_str().unwrap_or_default();
        match (method, &message["id"]) {
            ("", id) if id.is_u64() => {
                self.answered(id.as_u64().unwrap_or_default(), &message, &shown_message)
            }
            ("session/update", Value::Null) if self.remembering => Heard::default(),
            ("session/update", Value::Null) => {
                self.reader.update(&shown_message["params"]["update"], &self.refused).into()
            }
            ("", _) => self.reader.unknown(shown).into(),
            // News of the protocol, not of the work.
            (_, Value::Null) => Heard::default(),
            (_, id) => self.requested(method, id, &message["params"], &shown_message["params"]),
        }
    }

    fn answer(&mut self, item_id: &str, answer: &AgentRequestAnswer) -> Vec<String> {
        let Some(waiting) = self.waiting.remove(item_id) else { return Vec::new() };
        if *answer == AgentRequestAnswer::Deny {
            self.refused.insert(item_id.to_owned());
        } else {
            self.refused.remove(item_id);
        }
        vec![reply(&waiting.request_id, &outcome(&waiting.options, answer))]
    }
}

/// The answer in the words of the CLI. What it does not offer cancels the request, which refuses.
fn outcome(options: &Value, answer: &AgentRequestAnswer) -> Value {
    let kind = match answer {
        AgentRequestAnswer::AllowOnce => "allow_once",
        AgentRequestAnswer::AllowForRun => "allow_always",
        _ => "reject_once",
    };
    let chosen = option(options, kind).map_or_else(
        || json!({ "outcome": "cancelled" }),
        |id| json!({ "outcome": "selected", "optionId": id }),
    );
    json!({ "outcome": chosen })
}

fn option<'a>(options: &'a Value, kind: &str) -> Option<&'a Value> {
    let own = options.as_array()?.iter().find(|own| own["kind"] == json!(kind))?;
    Some(&own["optionId"])
}

fn request(id: u64, method: &str, params: &Value) -> String {
    json!({ "jsonrpc": "2.0", "id": id, "method": method, "params": params }).to_string()
}

fn reply(id: &Value, result: &Value) -> String {
    json!({ "jsonrpc": "2.0", "id": id, "result": result }).to_string()
}
