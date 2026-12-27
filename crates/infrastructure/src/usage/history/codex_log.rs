//! [`CodexLog`].

use domain::TokenCounts;
use serde::Deserialize;
use serde_json::Value;

use super::counted_answer::CountedAnswer;
use super::log_format::{LogFormat, LogState, unix_ms};

/// `~/.codex/sessions/<year>/<month>/<day>/rollout-*.jsonl`, and the archived ones.
pub(super) struct CodexLog;

/// The only lines that matter.
const KINDS: [&str; 4] =
    ["\"session_meta\"", "\"turn_context\"", "\"token_usage_record\"", "\"token_count\""];

#[derive(Deserialize)]
struct Line {
    #[serde(rename = "type")]
    kind: String,
    timestamp: Option<String>,
    payload: Payload,
}

#[derive(Deserialize)]
struct Payload {
    #[serde(rename = "type")]
    kind: Option<String>,
    id: Option<String>,
    cwd: Option<String>,
    source: Option<Value>,
    model: Option<String>,
    response_id: Option<String>,
    usage: Option<Usage>,
    info: Option<Info>,
}

#[derive(Deserialize)]
struct Info {
    total_token_usage: Option<Usage>,
    last_token_usage: Option<Usage>,
}

/// The input has what came from the cache and what went to it, and the output has the reasoning.
#[derive(Deserialize, Default, Clone, Copy)]
#[serde(default)]
struct Usage {
    #[serde(rename = "input_tokens")]
    input: u64,
    #[serde(rename = "cached_input_tokens")]
    cached: u64,
    #[serde(rename = "cache_write_input_tokens")]
    written: u64,
    #[serde(rename = "output_tokens")]
    output: u64,
}

impl Usage {
    const fn tokens(self) -> TokenCounts {
        let cache = self.cached.saturating_add(self.written);
        TokenCounts {
            input: self.input.saturating_sub(cache),
            cached: self.cached,
            written: self.written,
            written_long: 0,
            output: self.output,
        }
    }
}

impl LogFormat for CodexLog {
    fn provider(&self) -> &'static str {
        "codex_cli"
    }

    fn read(&self, line: &str, state: &mut LogState) -> Option<CountedAnswer> {
        // Most of a file is what was said: it is not even read.
        if !KINDS.iter().any(|kind| line.contains(kind)) {
            return None;
        }
        let line: Line = serde_json::from_str(line).ok()?;
        let (at_unix_ms, own) = (unix_ms(line.timestamp.as_deref()?)?, line.payload);
        let (name, usage, model) = match (line.kind.as_str(), own.kind.as_deref()) {
            // A session that came from another has the beginning of the other one too.
            ("session_meta", _) if state.session.is_none() => {
                state.session = own.id;
                state.began_at_unix_ms = Some(at_unix_ms);
                state.folder = own.cwd;
                let by_person = |source: &Value| matches!(source.as_str(), Some("cli" | "vscode"));
                state.by_program = own.source.is_some_and(|source| !by_person(&source));
                return None;
            }
            ("turn_context", _) => {
                state.model = own.model.or_else(|| state.model.take());
                state.folder = own.cwd.or_else(|| state.folder.take());
                return None;
            }
            ("token_usage_record", _) => {
                state.tells_each_answer = true;
                (own.response_id?, own.usage?, own.model)
            }
            // Earlier versions only have this one, and write it again when nothing was consumed.
            ("event_msg", Some("token_count")) if !state.tells_each_answer => {
                let info = own.info?;
                let (total, last) = (info.total_token_usage?, info.last_token_usage?);
                let model = state.model.as_deref().unwrap_or_default();
                let sums = [total.input, total.cached, total.output];
                (format!("{model} {sums:?} {:?}", last.tokens()), last, None)
            }
            _ => return None,
        };
        Some(CountedAnswer {
            name: format!("codex_cli {name}"),
            at_unix_ms,
            model: model.or_else(|| state.model.clone()),
            folder: state.folder.clone(),
            session: state.session.clone()?,
            session_began_at_unix_ms: state.began_at_unix_ms?,
            by_program: state.by_program,
            tokens: usage.tokens(),
        })
    }
}
