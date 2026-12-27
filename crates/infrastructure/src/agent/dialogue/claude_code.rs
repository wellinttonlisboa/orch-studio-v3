//! Claude Code: `--input-format stream-json --permission-prompt-tool stdio`.

use std::collections::HashMap;

use domain::{
    AgentAsk, AgentItemState, AgentOutputChange, AgentRequestAnswer, PermissionCeiling,
    QuestionAnswer, RunAllowance,
};
use serde_json::{Value, json};

use super::{AgentDialogue, Heard, SeenImage, WorkEnd};
use crate::agent::output::{AgentOutputReader, ClaudeCodeReader, ToolNames, questions};

/// The tool that asks the person. The CLI lets it through the same door as the permissions.
const QUESTION_TOOL: &str = "AskUserQuestion";
/// What the agent hears. It reads English better than the language of the screen.
const REFUSED: &str = "The person refused this.";
const OVER_THE_CEILING: &str = "This agent may not do this. Nobody can allow it during the run.";
const LEFT_TO_AGENT: &str = "The person leaves this decision to you. Go on with what you recommend, and say what you chose.";

/// A request that waits for a person, as it came.
struct Waiting {
    request_id: Value,
    input: Value,
    suggestions: Vec<Value>,
}

pub struct ClaudeCodeDialogue {
    reader: ClaudeCodeReader,
    prompt: String,
    images: Vec<SeenImage>,
    ceiling: PermissionCeiling,
    waiting: HashMap<String, Waiting>,
}

impl ClaudeCodeDialogue {
    /// `cost_before` is what the session cost until now, when it goes on with one.
    pub fn new(
        tools: ToolNames,
        prompt: String,
        images: Vec<SeenImage>,
        ceiling: PermissionCeiling,
        cost_before: f64,
    ) -> Self {
        let reader = ClaudeCodeReader::new(tools).after(cost_before);
        Self { reader, prompt, images, ceiling, waiting: HashMap::new() }
    }

    fn requested(&mut self, message: &Value, shown: &Value) -> Heard {
        let request = &message["request"];
        if request["subtype"] != json!("can_use_tool") {
            let error = json!({
                "subtype": "error",
                "request_id": message["request_id"],
                "error": "not supported",
            });
            return Heard { say: vec![control_response(&error)], ..Heard::default() };
        }
        let id = request["tool_use_id"].as_str().unwrap_or_default().to_owned();
        let tool = request["tool_name"].as_str().unwrap_or_default();
        let shown = &shown["request"];
        let suggestions = for_run(&request["permission_suggestions"]);
        let ask = if tool == QUESTION_TOOL {
            AgentAsk::Questions(questions(&shown["input"]))
        } else if self.ceiling == PermissionCeiling::ReadOnly {
            self.reader.decide(&id, AgentItemState::Declined);
            let say = vec![decision(&message["request_id"], &denied(OVER_THE_CEILING))];
            return Heard { say, ..Heard::default() };
        } else {
            AgentAsk::Permission {
                reason: reason(shown),
                for_run: allowance(&for_run(&shown["permission_suggestions"])),
            }
        };
        let kind = self.reader.kind_of(tool, &shown["input"]);
        let waiting = Waiting {
            request_id: message["request_id"].clone(),
            input: request["input"].clone(),
            suggestions,
        };
        self.waiting.insert(id.clone(), waiting);
        vec![AgentOutputChange::Asked { id, kind, ask }].into()
    }

    fn withdrawn(&mut self, request_id: &Value) -> Heard {
        let own = self.waiting.iter().find(|(_, waiting)| waiting.request_id == *request_id);
        let Some(id) = own.map(|(id, _)| id.clone()) else { return Heard::default() };
        self.waiting.remove(&id);
        vec![AgentOutputChange::Withdrawn { id }].into()
    }
}

impl AgentDialogue for ClaudeCodeDialogue {
    fn takes_answers(&self) -> bool {
        true
    }

    fn open(&mut self) -> Vec<String> {
        let words = std::mem::take(&mut self.prompt);
        let content = if self.images.is_empty() {
            json!(words)
        } else {
            let images = std::mem::take(&mut self.images).into_iter().map(|own| {
                let source = json!({
                    "type": "base64", "media_type": own.media_type, "data": own.data,
                });
                json!({ "type": "image", "source": source })
            });
            let words = json!({ "type": "text", "text": words });
            Value::Array(images.chain([words]).collect())
        };
        let message = json!({
            "type": "user",
            "message": { "role": "user", "content": content },
            "parent_tool_use_id": null,
            "session_id": "",
        });
        vec![message.to_string()]
    }

    fn hear(&mut self, raw: &str, shown: &str) -> Heard {
        let message: Value = serde_json::from_str(raw).unwrap_or_default();
        match message["type"].as_str() {
            Some("control_request") => {
                self.requested(&message, &serde_json::from_str(shown).unwrap_or_default())
            }
            Some("control_cancel_request") => self.withdrawn(&message["request_id"]),
            Some("result") => {
                let failed = message["is_error"].as_bool().unwrap_or(false);
                let over = if failed { WorkEnd::Failed } else { WorkEnd::Done };
                Heard { over: Some(over), ..self.reader.read(shown).into() }
            }
            _ => self.reader.read(shown).into(),
        }
    }

    fn answer(&mut self, item_id: &str, answer: &AgentRequestAnswer) -> Vec<String> {
        let Some(waiting) = self.waiting.remove(item_id) else { return Vec::new() };
        let Waiting { request_id, mut input, suggestions } = waiting;
        let answer = match answer {
            AgentRequestAnswer::AllowOnce => json!({ "behavior": "allow", "updatedInput": input }),
            AgentRequestAnswer::AllowForRun => json!({
                "behavior": "allow",
                "updatedInput": input,
                "updatedPermissions": suggestions,
            }),
            AgentRequestAnswer::Deny => {
                self.reader.decide(item_id, AgentItemState::Declined);
                denied(REFUSED)
            }
            AgentRequestAnswer::LeaveToAgent => {
                self.reader.decide(item_id, AgentItemState::Completed);
                denied(LEFT_TO_AGENT)
            }
            AgentRequestAnswer::Answer(answers) => {
                self.reader.decide(item_id, AgentItemState::Completed);
                input["answers"] = by_question(&input, answers);
                json!({ "behavior": "allow", "updatedInput": input })
            }
        };
        vec![decision(&request_id, &answer)]
    }

    fn end(&mut self) -> Vec<AgentOutputChange> {
        self.reader.end()
    }
}

fn control_response(response: &Value) -> String {
    json!({ "type": "control_response", "response": response }).to_string()
}

fn decision(request_id: &Value, answer: &Value) -> String {
    control_response(&json!({
        "subtype": "success",
        "request_id": request_id,
        "response": answer,
    }))
}

fn denied(message: &str) -> Value {
    json!({ "behavior": "deny", "message": message })
}

/// The CLI repeats what the screen already shows, such as the path, when it has nothing to add.
fn reason(request: &Value) -> String {
    let own = request["input"]["description"].as_str().unwrap_or_default();
    let why = request["decision_reason"].as_str().unwrap_or_default();
    [own, why].into_iter().filter(|text| !text.is_empty()).collect::<Vec<_>>().join(" · ")
}

/// What the CLI suggests to allow from now on, kept to this run. It suggests wider things together
/// with a rule for the action; the rule alone is enough.
fn for_run(suggestions: &Value) -> Vec<Value> {
    let own: Vec<_> = suggestions.as_array().into_iter().flatten().collect();
    let kept = ["addRules", "setMode", "addDirectories"].into_iter().find_map(|kind| {
        let fits = |own: &&&Value| {
            own["type"] == json!(kind)
                && (kind != "addRules" || own["behavior"] == json!("allow"))
                && (kind != "setMode" || own["mode"] == json!("acceptEdits"))
        };
        let found: Vec<_> = own.iter().filter(fits).map(|own| (*own).clone()).collect();
        (!found.is_empty()).then_some(found)
    });
    let mut kept = kept.unwrap_or_default();
    for suggestion in &mut kept {
        suggestion["destination"] = json!("session");
    }
    kept
}

fn allowance(suggestions: &[Value]) -> RunAllowance {
    let mut patterns = Vec::new();
    for suggestion in suggestions {
        if suggestion["type"] == json!("setMode") {
            return RunAllowance::EveryFileChange;
        }
        for rule in suggestion["rules"].as_array().into_iter().flatten() {
            let own = rule["ruleContent"].as_str().or_else(|| rule["toolName"].as_str());
            patterns.extend(own.map(str::to_owned));
        }
        let folders = suggestion["directories"].as_array().into_iter().flatten();
        patterns.extend(folders.filter_map(Value::as_str).map(str::to_owned));
    }
    if patterns.is_empty() { RunAllowance::None } else { RunAllowance::Matching(patterns) }
}

/// The CLI wants the answers under the text of each question.
fn by_question(input: &Value, answers: &[QuestionAnswer]) -> Value {
    let asked = input["questions"].as_array().into_iter().flatten().zip(questions(input));
    let own = asked.filter_map(|(raw, question)| {
        let answer = answers.iter().find(|answer| answer.question_id == question.id)?;
        Some((raw["question"].as_str()?.to_owned(), json!(answer.words.join(", "))))
    });
    Value::Object(own.collect())
}

#[cfg(test)]
mod tests {
    use domain::AgentItemKind;

    use super::*;

    #[test]
    fn a_rule_is_enough_and_never_outlives_the_run() {
        let suggestions = json!([
            { "type": "addRules", "behavior": "allow", "destination": "localSettings",
              "rules": [{ "toolName": "Bash", "ruleContent": "pnpm add *" }] },
            { "type": "setMode", "mode": "acceptEdits", "destination": "session" },
        ]);
        let kept = for_run(&suggestions);
        assert_eq!((kept.len(), &kept[0]["destination"]), (1, &json!("session")));
        assert_eq!(allowance(&kept), RunAllowance::Matching(vec!["pnpm add *".to_owned()]));
        let bypass = json!([{ "type": "setMode", "mode": "bypassPermissions" }]);
        assert_eq!(allowance(&for_run(&bypass)), RunAllowance::None);
        assert!(matches!(
            ClaudeCodeReader::new(ToolNames::new(std::path::Path::new("/"), vec![]))
                .kind_of(QUESTION_TOOL, &json!({})),
            AgentItemKind::Question { .. }
        ));
    }
}
