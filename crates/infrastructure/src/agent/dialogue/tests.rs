use std::path::Path;

use domain::{
    AgentAsk, AgentItemKind, AgentItemState, AgentOutputLog, AgentRequestAnswer, PermissionCeiling,
    QuestionAnswer, RunAllowance,
};
use serde_json::{Value, json};

use super::{
    AgentDialogue, ClaudeCodeDialogue, CodexAppServerDialogue, CodexThread, Heard, WorkEnd,
};
use crate::agent::output::ToolNames;

fn tools() -> ToolNames {
    ToolNames::new(Path::new("/work"), Vec::new())
}

fn claude(ceiling: PermissionCeiling) -> ClaudeCodeDialogue {
    ClaudeCodeDialogue::new(tools(), "do it".to_owned(), ceiling)
}

fn codex(ceiling: PermissionCeiling) -> CodexAppServerDialogue {
    let thread = CodexThread {
        folder: "/work".to_owned(),
        prompt: "do it".to_owned(),
        model: Some("some-model".to_owned()),
        instructions: None,
        ceiling,
    };
    CodexAppServerDialogue::new(tools(), thread)
}

/// Plays a recorded run. `person` answers each item that waits. Gives the work, what this side
/// said, and how the work ended.
fn play(
    dialogue: &mut dyn AgentDialogue,
    stream: &str,
    person: impl Fn(&AgentItemKind) -> AgentRequestAnswer,
) -> (AgentOutputLog, Vec<Value>, Option<WorkEnd>) {
    let (mut log, mut end) = (AgentOutputLog::default(), None);
    let mut said = dialogue.open();
    for line in stream.lines() {
        let Heard { changes, say, over } = dialogue.hear(line, line);
        for change in changes {
            log.apply(change, 1);
        }
        said.extend(say);
        end = end.or(over);
        let waiting = log.items.iter().find(|item| item.waits()).cloned();
        if let Some(item) = waiting {
            let answer = person(&item.kind);
            log.answer(&item.id, answer.clone(), 2).expect("fits");
            said.extend(dialogue.answer(&item.id, &answer));
        }
    }
    (log, said.iter().map(|line| serde_json::from_str(line).expect("json")).collect(), end)
}

fn green() -> AgentRequestAnswer {
    AgentRequestAnswer::Answer(vec![QuestionAnswer {
        question_id: "0".to_owned(),
        words: vec!["Green, please".to_owned()],
    }])
}

#[test]
fn claude_code_hears_a_permission_a_refusal_and_an_answer() {
    let stream = include_str!("../output/fixtures/recorded/claude_code_asking.jsonl");
    let mut dialogue = claude(PermissionCeiling::WorkspaceWrite);
    let (log, said, end) = play(&mut dialogue, stream, |kind| match kind {
        AgentItemKind::Question { .. } => green(),
        AgentItemKind::Command { command, .. } if command.contains("deny") => {
            AgentRequestAnswer::Deny
        }
        _ => AgentRequestAnswer::AllowForRun,
    });
    assert_eq!(end, Some(WorkEnd::Done));
    assert_eq!(said[0]["message"]["content"], "do it");

    let answers: Vec<_> = said[1..].iter().map(|own| &own["response"]["response"]).collect();
    assert_eq!(answers.len(), 3);
    assert_eq!(answers[0]["behavior"], "allow");
    assert_eq!(answers[0]["updatedInput"]["command"], "echo hi; exit 3");
    assert_eq!(answers[0]["updatedPermissions"][0]["destination"], "session");
    assert_eq!(answers[1]["behavior"], "deny");
    assert_eq!(answers[2]["updatedInput"]["answers"], json!({ "Which color?": "Green, please" }));

    let find = |wanted: fn(&AgentItemKind) -> bool| {
        log.items.iter().filter(|item| wanted(&item.kind)).collect::<Vec<_>>()
    };
    let commands = find(|kind| matches!(kind, AgentItemKind::Command { .. }));
    assert_eq!(commands[0].state, AgentItemState::Failed);
    let AgentAsk::Permission { reason, for_run } =
        &commands[0].request.as_ref().expect("asked").ask
    else {
        panic!("a permission")
    };
    assert_eq!(reason, "Say hi");
    assert!(matches!(for_run, RunAllowance::Matching(patterns) if !patterns.is_empty()));
    // What the CLI tells the agent about the decision is not for the person.
    assert_eq!((commands[1].state, commands[1].output.as_str()), (AgentItemState::Declined, ""));
    let question = find(|kind| matches!(kind, AgentItemKind::Question { .. }))[0];
    assert_eq!((question.state, question.output.as_str()), (AgentItemState::Completed, ""));
    assert!(!log.waits());
}

#[test]
fn a_read_only_claude_code_may_ask_questions_and_nothing_else() {
    let stream = include_str!("../output/fixtures/recorded/claude_code_asking.jsonl");
    let mut dialogue = claude(PermissionCeiling::ReadOnly);
    let (log, said, _) = play(&mut dialogue, stream, |_| AgentRequestAnswer::LeaveToAgent);
    let asked = log.items.iter().filter(|item| item.request.is_some());
    assert!(asked.clone().all(|item| matches!(item.kind, AgentItemKind::Question { .. })));
    assert_eq!(asked.count(), 1);
    assert!(said[1..].iter().all(|own| own["response"]["response"]["behavior"] == "deny"));
}

#[test]
fn claude_code_gets_its_input_back_whole_and_the_screen_does_not_see_the_secret() {
    let request = |secret: &str| {
        json!({ "type": "control_request", "request_id": "r", "request": {
            "subtype": "can_use_tool", "tool_name": "Bash", "tool_use_id": "t",
            "input": { "command": format!("curl -H {secret}") },
        }})
        .to_string()
    };
    let mut dialogue = claude(PermissionCeiling::ApprovalRequired);
    let heard = dialogue.hear(&request("s3cret"), &request("[TOKEN]"));
    assert!(!format!("{heard:?}").contains("s3cret"), "{heard:?}");
    let said = dialogue.answer("t", &AgentRequestAnswer::AllowOnce);
    assert!(said[0].contains("curl -H s3cret"), "{said:?}");
    assert!(dialogue.answer("t", &AgentRequestAnswer::AllowOnce).is_empty());
}

#[test]
fn claude_code_is_never_left_without_an_answer() {
    let mut dialogue = claude(PermissionCeiling::WorkspaceWrite);
    let other =
        r#"{"type":"control_request","request_id":"r","request":{"subtype":"hook_callback"}}"#;
    assert!(dialogue.hear(other, other).say[0].contains("not supported"));

    let ask = r#"{"type":"control_request","request_id":"q","request":{"subtype":"can_use_tool","tool_name":"Bash","tool_use_id":"t","input":{"command":"ls"}}}"#;
    let mut log = AgentOutputLog::default();
    let gone = r#"{"type":"control_cancel_request","request_id":"q"}"#;
    for (line, waits) in [(ask, true), (gone, false)] {
        for change in dialogue.hear(line, line).changes {
            log.apply(change, 1);
        }
        assert_eq!(log.waits(), waits);
    }
}

#[test]
fn codex_starts_its_turn_and_hears_a_refusal() {
    let stream = include_str!("../output/fixtures/recorded/codex_app_server.jsonl");
    let mut dialogue = codex(PermissionCeiling::WorkspaceWrite);
    let (log, said, end) = play(&mut dialogue, stream, |_| AgentRequestAnswer::Deny);
    assert_eq!(end, Some(WorkEnd::Done));
    let methods: Vec<_> = said.iter().filter_map(|own| own["method"].as_str()).collect();
    assert_eq!(methods, ["initialize", "initialized", "thread/start", "turn/start"]);
    assert_eq!(said[2]["params"]["sandbox"], "workspace-write");
    assert_eq!(said[2]["params"]["approvalPolicy"], "on-request");
    assert!(said[3]["params"]["threadId"].is_string());
    assert_eq!(said[4], json!({ "id": 0, "result": { "decision": "decline" } }));

    let item = log.items.iter().find(|item| item.request.is_some()).expect("asked");
    assert_eq!(item.state, AgentItemState::Declined);
    let AgentAsk::Permission { reason, .. } = &item.request.as_ref().expect("asked").ask else {
        panic!("a permission")
    };
    assert_eq!(reason, "Need to write outside");
    assert!(log.model.is_some() && log.usage.is_final && log.usage.output_tokens.is_some());
    assert_eq!(log.answer_text(), "Done.");
}

#[test]
fn codex_questions_end_when_the_server_heard_the_answer() {
    let stream = [
        r#"{"method":"item/tool/requestUserInput","id":7,"params":{"itemId":"q","questions":[{"id":"color","header":"Color","question":"Which color?","isOther":true,"isSecret":false,"options":[{"label":"Red","description":"Warm"}]}]}}"#,
        r#"{"method":"serverRequest/resolved","params":{"requestId":7}}"#,
    ]
    .join("\n");
    let (log, said, _) = play(&mut codex(PermissionCeiling::ReadOnly), &stream, |_| {
        AgentRequestAnswer::Answer(vec![QuestionAnswer {
            question_id: "color".to_owned(),
            words: vec!["Red".to_owned()],
        }])
    });
    let answers = json!({ "answers": { "color": { "answers": ["Red"] } } });
    assert_eq!(said[1], json!({ "id": 7, "result": answers }));
    assert_eq!(log.items[0].state, AgentItemState::Completed);
}

#[test]
fn codex_refuses_alone_what_no_person_may_allow() {
    let mut dialogue = codex(PermissionCeiling::ReadOnly);
    for (method, refusal) in [
        ("item/commandExecution/requestApproval", "decline"),
        ("item/fileChange/requestApproval", "decline"),
        ("mcpServer/elicitation/request", "decline"),
        ("item/permissions/requestApproval", "permissions"),
        ("item/tool/call", "error"),
    ] {
        let line = json!({ "method": method, "id": 1, "params": { "itemId": "i" } }).to_string();
        let heard = dialogue.hear(&line, &line);
        assert!(heard.changes.is_empty(), "{method}");
        assert!(heard.say[0].contains(refusal), "{method}: {:?}", heard.say);
    }
    let secret = r#"{"method":"item/tool/requestUserInput","id":1,"params":{"itemId":"i","questions":[{"id":"p","question":"Password?","isSecret":true}]}}"#;
    assert!(dialogue.hear(secret, secret).changes.is_empty());
}

#[test]
fn a_turn_that_codex_could_not_do_is_a_failure() {
    let refused = r#"{"id":2,"error":{"code":-32600,"message":"no such model"}}"#;
    let failed = r#"{"method":"turn/completed","params":{"turn":{"status":"failed","error":{"message":"boom","codexErrorInfo":"other"}}}}"#;
    let limits = r#"{"method":"account/rateLimits/updated","params":{"rateLimits":{"primary":{"usedPercent":100,"resetsAt":1767225600},"secondary":{"usedPercent":40,"resetsAt":1867225600}}}}"#;
    let limited = r#"{"method":"turn/completed","params":{"turn":{"status":"failed","error":{"message":"x","codexErrorInfo":"usageLimitExceeded"}}}}"#;
    let retried =
        r#"{"method":"error","params":{"error":{"message":"Reconnecting"},"willRetry":true}}"#;
    for (stream, message) in [
        (refused.to_owned(), Some("no such model")),
        (format!("{retried}\n{failed}"), Some("boom")),
        (format!("{limits}\n{limited}"), None),
    ] {
        let mut dialogue = codex(PermissionCeiling::ReadOnly);
        let (log, _, end) = play(&mut dialogue, &stream, |_| AgentRequestAnswer::Deny);
        assert_eq!(end, Some(WorkEnd::Failed));
        let errors: Vec<_> = log
            .items
            .iter()
            .filter_map(|item| match &item.kind {
                AgentItemKind::Error { message } => Some(message.as_str()),
                _ => None,
            })
            .collect();
        assert_eq!(errors, message.into_iter().collect::<Vec<_>>());
        let resets = log.limit.and_then(|limit| limit.resets_at_unix_ms);
        assert_eq!(resets, message.is_none().then_some(1_767_225_600_000));
    }
}
