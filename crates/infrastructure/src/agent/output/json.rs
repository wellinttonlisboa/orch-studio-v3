//! Lines of JSON.

use domain::{AgentItemKind, AgentOutputChange};
use serde_json::Value;

/// Gives a number to the items that come without one of their own.
#[derive(Default)]
pub(super) struct Numbering(u32);

impl Numbering {
    pub(super) fn next(&mut self, what: &str) -> String {
        self.0 += 1;
        format!("{what}-{}", self.0)
    }

    /// Keeps a line that the reader does not know.
    pub(super) fn unknown(&mut self, line: &str) -> Vec<AgentOutputChange> {
        let line = line.trim_end();
        if line.trim().is_empty() {
            return Vec::new();
        }
        vec![AgentOutputChange::Started {
            id: self.next("unknown"),
            parent_id: None,
            kind: AgentItemKind::Unknown { line: line.to_owned() },
        }]
    }

    /// Text of a failure told by the CLI.
    pub(super) fn error(&mut self, message: &str) -> AgentOutputChange {
        AgentOutputChange::Started {
            id: self.next("error"),
            parent_id: None,
            kind: AgentItemKind::Error { message: message.to_owned() },
        }
    }
}

/// The object of a line, when it is one.
pub(super) fn object(line: &str) -> Option<Value> {
    serde_json::from_str::<Value>(line.trim()).ok().filter(Value::is_object)
}

/// Text at a path such as `/item/id`, or empty.
pub(super) fn text<'a>(value: &'a Value, pointer: &str) -> &'a str {
    value.pointer(pointer).and_then(Value::as_str).unwrap_or_default()
}

pub(super) fn number(value: &Value, pointer: &str) -> Option<u64> {
    value.pointer(pointer).and_then(Value::as_u64)
}

/// Text of a result: a string, a list of blocks with text, or the JSON itself.
pub(super) fn content(value: &Value) -> String {
    match value {
        Value::Null => String::new(),
        Value::String(text) => text.clone(),
        Value::Array(blocks) if blocks.iter().any(|block| block["text"].is_string()) => {
            let texts: Vec<_> = blocks.iter().filter_map(|block| block["text"].as_str()).collect();
            texts.join("\n")
        }
        other => other.to_string(),
    }
}
