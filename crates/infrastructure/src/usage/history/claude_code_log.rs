//! [`ClaudeCodeLog`].

use domain::TokenCounts;
use serde::Deserialize;

use super::counted_answer::CountedAnswer;
use super::log_format::{LogFormat, LogState, unix_ms};

/// Model of the messages that the CLI writes by itself.
const NO_MODEL: &str = "<synthetic>";

/// `~/.claude/projects/<folder>/<session>.jsonl`, and the files of its subagents.
pub(super) struct ClaudeCodeLog;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Line {
    #[serde(rename = "type")]
    kind: String,
    timestamp: Option<String>,
    cwd: Option<String>,
    session_id: Option<String>,
    entrypoint: Option<String>,
    message: Option<Message>,
}

#[derive(Deserialize)]
struct Message {
    id: Option<String>,
    model: Option<String>,
    usage: Option<Usage>,
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct Usage {
    input_tokens: u64,
    cache_creation_input_tokens: u64,
    cache_read_input_tokens: u64,
    output_tokens: u64,
    cache_creation: Option<CacheCreation>,
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct CacheCreation {
    ephemeral_1h_input_tokens: u64,
}

impl LogFormat for ClaudeCodeLog {
    fn provider(&self) -> &'static str {
        "claude_code"
    }

    fn read(&self, line: &str, state: &mut LogState) -> Option<CountedAnswer> {
        // Most of a file is what was said: it is not even read.
        if !(line.contains("\"usage\"") || state.began_at_unix_ms.is_none()) {
            return None;
        }
        let line: Line = serde_json::from_str(line).ok()?;
        let at_unix_ms = unix_ms(line.timestamp.as_deref()?)?;
        let began = *state.began_at_unix_ms.get_or_insert(at_unix_ms);
        if line.kind != "assistant" {
            return None;
        }
        let message = line.message?;
        let (model, usage) = (message.model?, message.usage?);
        if model == NO_MODEL {
            return None;
        }
        state.session = line.session_id.or_else(|| state.session.take());
        let written_long = usage.cache_creation.map_or(0, |own| own.ephemeral_1h_input_tokens);
        Some(CountedAnswer {
            name: format!("claude_code {}", message.id?),
            at_unix_ms,
            model: Some(model),
            folder: line.cwd,
            session: state.session.clone()?,
            session_began_at_unix_ms: began,
            by_program: line.entrypoint.is_some_and(|own| own.starts_with("sdk")),
            tokens: TokenCounts {
                input: usage.input_tokens,
                cached: usage.cache_read_input_tokens,
                written: usage.cache_creation_input_tokens.saturating_sub(written_long),
                written_long,
                output: usage.output_tokens,
            },
        })
    }
}
