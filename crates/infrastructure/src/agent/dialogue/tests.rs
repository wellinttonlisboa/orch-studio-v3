use std::path::Path;

use domain::{
    AgentAsk, AgentItemKind, AgentItemState, AgentMemory, AgentOutputLog, AgentRequestAnswer,
    PermissionCeiling, QuestionAnswer, ResumedSession, RunAllowance, SessionAsk,
};
use serde_json::{Value, json};

use AgentItemState::{Completed, Declined, Failed};

use super::{
    AcpDialogue, AcpSession, AgentDialogue, ClaudeCodeDialogue, CodexAppServerDialogue,
    CodexThread, Heard, SeenImage, WorkEnd,
};
use crate::agent::output::ToolNames;

fn tools() -> ToolNames {
    ToolNames::new(Path::new("/work"), Vec::new())
}

fn claude(ceiling: PermissionCeiling) -> ClaudeCodeDialogue {
    ClaudeCodeDialogue::new(tools(), "do it".to_owned(), Vec::new(), ceiling, 0.0)
}

fn codex(ceiling: PermissionCeiling) -> CodexAppServerDialogue {
    let thread = CodexThread {
        folder: "/work".to_owned(),
        prompt: "do it".to_owned(),
        images: Vec::new(),
        model: Some("some-model".to_owned()),
        instructions: None,
        ceiling,
        memory: AgentMemory::None,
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
    let stream = include_str!("../output/fixtures/recorded/codex.jsonl");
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
fn a_command_of_codex_shows_what_it_prints_while_it_runs() {
    let stream = [
        r#"{"method":"item/started","params":{"item":{"id":"c","type":"commandExecution","command":"make","status":"inProgress"}}}"#,
        r#"{"method":"item/commandExecution/outputDelta","params":{"threadId":"t","turnId":"u","itemId":"c","delta":"one\n"}}"#,
        r#"{"method":"item/commandExecution/outputDelta","params":{"threadId":"t","turnId":"u","itemId":"c","delta":"two"}}"#,
    ]
    .join("\n");
    let mut dialogue = codex(PermissionCeiling::WorkspaceWrite);
    let (mut log, _, _) = play(&mut dialogue, &stream, |_| AgentRequestAnswer::Deny);
    let printed = log.take_printed(str::to_owned);
    assert_eq!((printed[0].id.as_str(), printed[0].output.as_str()), ("c", "one\ntwo"));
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

fn acp(ceiling: PermissionCeiling) -> AcpDialogue {
    let session = AcpSession {
        folder: "/work".to_owned(),
        prompt: "do it".to_owned(),
        images: Vec::new(),
        ceiling,
        memory: AgentMemory::None,
    };
    AcpDialogue::new(ToolNames::new(Path::new("/work"), vec!["docs".to_owned()]), session)
}

fn kinds(log: &AgentOutputLog) -> Vec<(String, AgentItemState)> {
    let own = |kind: &AgentItemKind| match kind {
        AgentItemKind::Command { command, exit_code } => format!("command {command} {exit_code:?}"),
        AgentItemKind::FileChange { files } => {
            let own = files.iter().map(|own| {
                format!("{} +{} -{}", own.path, own.added.unwrap_or(0), own.removed.unwrap_or(0))
            });
            format!("change {}", own.collect::<Vec<_>>().join(" "))
        }
        AgentItemKind::FileRead { path } => format!("read {path}"),
        AgentItemKind::Search { query } => format!("search {query}"),
        AgentItemKind::Web { query } => format!("web {query}"),
        AgentItemKind::McpTool { server, tool, .. } => format!("mcp {server} {tool}"),
        AgentItemKind::Subagent { task } => format!("agent {task}"),
        AgentItemKind::Plan { steps } => format!("plan {}", steps.len()),
        other => format!("{other:?}"),
    };
    let actions = log
        .items
        .iter()
        .filter(|item| item.kind.is_action() || matches!(item.kind, AgentItemKind::Plan { .. }));
    actions.map(|item| (own(&item.kind), item.state)).collect()
}

#[test]
fn open_code_asks_before_it_changes_and_runs() {
    let stream = include_str!("../output/fixtures/recorded/open_code_acp.jsonl");
    let mut dialogue = acp(PermissionCeiling::ApprovalRequired);
    let (log, said, end) = play(&mut dialogue, stream, |kind| match kind {
        AgentItemKind::FileChange { .. } => AgentRequestAnswer::AllowForRun,
        _ => AgentRequestAnswer::AllowOnce,
    });
    assert_eq!(end, Some(WorkEnd::Done));
    let methods: Vec<_> = said.iter().filter_map(|own| own["method"].as_str()).collect();
    assert_eq!(methods, ["initialize", "session/new", "session/prompt"]);
    assert_eq!(said[1]["params"]["cwd"], "/work");
    assert!(said[2]["params"]["sessionId"].is_string());
    let chosen = |place: usize| &said[place]["result"]["outcome"]["optionId"];
    assert_eq!((chosen(3), chosen(5)), (&json!("always"), &json!("once")));
    // It wants to write through this side, which leaves the files to it.
    assert_eq!(said[4]["error"]["code"], -32_601);

    let own = [
        ("read a.txt", Completed),
        ("change a.txt +1 -1", Completed),
        ("command echo hi; exit 3 Some(3)", Failed),
        ("plan 2", AgentItemState::InProgress),
    ];
    assert_eq!(kinds(&log), own.map(|(kind, state)| (kind.to_owned(), state)));
    let asks: Vec<_> = log.items.iter().filter_map(|item| item.request.as_ref()).collect();
    let allowance = |place: usize| match &asks[place].ask {
        AgentAsk::Permission { for_run, .. } => for_run.clone(),
        AgentAsk::Questions(_) => panic!("a permission"),
    };
    assert_eq!((allowance(0), allowance(1)), (RunAllowance::EveryFileChange, RunAllowance::None));
    assert_eq!(log.items.iter().find(|item| item.output == "hi\n").map(|_| ()), Some(()));
    assert_eq!(log.model.as_deref(), Some("fake/m"));
    assert_eq!((log.usage.input_tokens, log.usage.output_tokens), (Some(100), Some(7)));
    assert!(log.answer_text().ends_with("All done."), "{}", log.answer_text());
}

#[test]
fn gemini_tells_the_same_by_the_names_in_its_ids() {
    let stream = include_str!("../output/fixtures/recorded/gemini_cli_acp.jsonl");
    // The folder is not trusted there, so the CLI asks for a change that the ceiling allows.
    let mut dialogue = acp(PermissionCeiling::WorkspaceWrite);
    let (log, said, end) = play(&mut dialogue, stream, |_| AgentRequestAnswer::Deny);
    assert_eq!(end, Some(WorkEnd::Done));
    let answers: Vec<_> =
        said[3..].iter().map(|own| own["result"]["outcome"]["optionId"].clone()).collect();
    assert_eq!(answers, ["proceed_once", "cancel"]);
    let own = [
        ("mcp docs get_docs", Completed),
        ("change new.txt +2 -0", Completed),
        ("read nothing", Failed),
        ("web Searching the web for: \"rust\"", Completed),
        ("web Processing URLs and instructions from prompt: \"see https://example.com\"", Declined),
        ("search 'hello' within ./", Completed),
        ("agent Delegating to agent 'codebase_investigator'", Completed),
    ];
    assert_eq!(kinds(&log), own.map(|(kind, state)| (kind.to_owned(), state)));
    let usage = log.usage;
    assert!(usage.cached_input_tokens > Some(0) && usage.input_tokens > Some(0), "{usage:?}");
}

fn asks(call: &Value) -> String {
    let options = json!([
        { "optionId": "yes", "kind": "allow_once" },
        { "optionId": "no", "kind": "reject_once" },
    ]);
    let params = json!({ "sessionId": "s", "toolCall": call, "options": options });
    json!({ "id": 9, "method": "session/request_permission", "params": params }).to_string()
}

#[test]
fn a_ceiling_answers_only_what_it_already_says() {
    let edit = |path: &str| {
        asks(&json!({ "toolCallId": "e", "kind": "edit", "locations": [{ "path": path }] }))
    };
    let run = asks(&json!({ "toolCallId": "r", "kind": "execute", "title": "ls" }));
    let todo = asks(&json!({ "toolCallId": "write_todos__1", "kind": "other" }));
    let answer = |ceiling, line: &str| {
        let heard = acp(ceiling).hear(line, line);
        let said = heard.say.first().map(|own| own.contains("yes"));
        assert_eq!(said.is_none(), !heard.changes.is_empty());
        said
    };
    let (project, all) = (PermissionCeiling::WorkspaceWrite, PermissionCeiling::ApprovalRequired);
    assert_eq!(answer(project, &edit("/work/a")), Some(true));
    assert_eq!(answer(project, &edit("/work/../etc/a")), None);
    assert_eq!(answer(project, &edit("/other/a")), None);
    assert_eq!(answer(project, &edit("a")), None);
    assert_eq!(answer(project, &run), None);
    assert_eq!(answer(all, &edit("/work/a")), None);
    assert_eq!(answer(all, &todo), Some(true));
    assert_eq!(answer(PermissionCeiling::ReadOnly, &edit("/work/a")), Some(false));
}

#[test]
fn an_acp_agent_says_why_it_could_not_work() {
    for (message, told) in [
        ("Internal error: bad key", "Internal error: bad key"),
        (r#"{"error":{"code":401,"message":"bad key"}}"#, "bad key"),
    ] {
        let line = json!({ "id": 3, "error": { "code": 401, "message": message } }).to_string();
        let heard = acp(PermissionCeiling::WorkspaceWrite).hear(&line, &line);
        assert_eq!(heard.over, Some(WorkEnd::Failed));
        assert!(format!("{:?}", heard.changes).contains(&format!("message: {told:?}")));
    }
    let line = json!({ "id": 3, "result": { "stopReason": "max_tokens" } }).to_string();
    let heard = acp(PermissionCeiling::WorkspaceWrite).hear(&line, &line);
    assert_eq!(heard.over, Some(WorkEnd::Failed));
}

fn going_on(ask: SessionAsk) -> AgentMemory {
    AgentMemory::GoOn(ResumedSession { id: "s1".to_owned(), ask, cost_micro_usd: 500_000 })
}

fn news() -> AgentMemory {
    going_on(SessionAsk::Say("only this".to_owned()))
}

fn codex_with(memory: AgentMemory) -> CodexAppServerDialogue {
    let thread = CodexThread {
        folder: "/work".to_owned(),
        prompt: "everything".to_owned(),
        images: Vec::new(),
        model: None,
        instructions: None,
        ceiling: PermissionCeiling::WorkspaceWrite,
        memory,
    };
    CodexAppServerDialogue::new(tools(), thread)
}

fn acp_with(memory: AgentMemory) -> AcpDialogue {
    let session = AcpSession {
        folder: "/work".to_owned(),
        prompt: "everything".to_owned(),
        images: Vec::new(),
        ceiling: PermissionCeiling::WorkspaceWrite,
        memory,
    };
    AcpDialogue::new(tools(), session)
}

/// How the thread was, then the turn of this run.
const CODEX_GOES_ON: &str = r#"{"id":1,"result":{}}
{"id":4,"result":{"thread":{"id":"s1"},"model":"m"}}
{"method":"thread/tokenUsage/updated","params":{"turnId":"old","tokenUsage":{"total":{"inputTokens":5000,"cachedInputTokens":4500,"outputTokens":250},"last":{"totalTokens":1050},"modelContextWindow":258400}}}
{"id":3,"result":{"turn":{"id":"new"}}}
{"method":"turn/started","params":{"turn":{"id":"new"}}}
{"method":"thread/tokenUsage/updated","params":{"turnId":"new","tokenUsage":{"total":{"inputTokens":7000,"cachedInputTokens":6300,"outputTokens":300},"last":{"totalTokens":2050},"modelContextWindow":258400}}}
{"method":"turn/completed","params":{"turn":{"id":"new","status":"completed"}}}"#;

#[test]
fn codex_goes_on_with_its_thread_and_counts_only_this_run() {
    let (log, said, end) =
        play(&mut codex_with(news()), CODEX_GOES_ON, |_| AgentRequestAnswer::Deny);
    assert_eq!(said[2]["method"], "thread/resume");
    assert_eq!((&said[2]["params"]["threadId"], end), (&json!("s1"), Some(WorkEnd::Done)));
    assert_eq!(said[3]["params"]["input"][0]["text"], "only this");
    assert_eq!((log.usage.input_tokens, log.usage.cached_input_tokens), (Some(200), Some(1800)));
    let context = log.context.expect("context");
    assert_eq!((context.began_tokens, context.used_tokens), (1050, 2050));
    assert_eq!((context.size_tokens, log.session), (Some(258_400), Some(("s1".to_owned(), true))));
}

#[test]
fn codex_sums_a_thread_up_and_tells_what_it_freed() {
    let stream = r#"{"id":1,"result":{}}
{"id":4,"result":{"thread":{"id":"s1"}}}
{"method":"thread/tokenUsage/updated","params":{"turnId":"old","tokenUsage":{"total":{"inputTokens":5000},"last":{"totalTokens":227000}}}}
{"id":3,"result":{}}
{"method":"turn/started","params":{"turn":{"id":"new"}}}
{"method":"item/started","params":{"item":{"type":"contextCompaction","id":"c"}}}
{"method":"thread/tokenUsage/updated","params":{"turnId":"new","tokenUsage":{"total":{"inputTokens":6000},"last":{"totalTokens":41000}}}}
{"method":"item/completed","params":{"item":{"type":"contextCompaction","id":"c"}}}
{"method":"turn/completed","params":{"turn":{"id":"new","status":"completed"}}}"#;
    let mut dialogue = codex_with(going_on(SessionAsk::SumUp));
    let (log, said, end) = play(&mut dialogue, stream, |_| AgentRequestAnswer::Deny);
    assert_eq!(
        (said[3]["method"].as_str(), end),
        (Some("thread/compact/start"), Some(WorkEnd::Done))
    );
    let summed = AgentItemKind::ContextCompaction { before: Some(227_000), after: Some(41_000) };
    assert_eq!((log.items.len(), &log.items[0].kind), (1, &summed));
    assert_eq!(log.usage.input_tokens, Some(1000));
}

#[test]
fn a_session_that_the_cli_lost_begins_again_with_everything() {
    let lost = r#"{"id":1,"result":{"agentCapabilities":{"loadSession":true}}}
{"id":4,"error":{"code":-32600,"message":"no rollout found"}}
{"id":2,"result":{"thread":{"id":"s2"},"sessionId":"s2"}}"#;
    let (log, said, end) = play(&mut codex_with(news()), lost, |_| AgentRequestAnswer::Deny);
    assert_eq!((said[3]["method"].as_str(), end), (Some("thread/start"), None));
    assert_eq!(said[3]["params"]["ephemeral"], false);
    assert_eq!(said[4]["params"]["input"][0]["text"], "everything");
    assert_eq!((log.items.len(), log.session.expect("session").0), (0, "s2".to_owned()));

    let (log, said, end) = play(&mut acp_with(news()), lost, |_| AgentRequestAnswer::Deny);
    let methods: Vec<_> = said.iter().filter_map(|own| own["method"].as_str()).collect();
    assert_eq!(methods, ["initialize", "session/load", "session/new", "session/prompt"]);
    assert_eq!((&said[3]["params"]["prompt"][0]["text"], end), (&json!("everything"), None));
    assert_eq!(log.session.expect("session").0, "s2");
}

#[test]
fn acp_goes_on_without_showing_the_past_or_counting_its_cost() {
    let stream = r#"{"id":1,"result":{"agentCapabilities":{"loadSession":true}}}
{"method":"session/update","params":{"update":{"sessionUpdate":"agent_message_chunk","content":{"type":"text","text":"old words"}}}}
{"id":4,"result":{}}
{"method":"session/update","params":{"update":{"sessionUpdate":"agent_message_chunk","content":{"type":"text","text":"new words"}}}}
{"method":"session/update","params":{"update":{"sessionUpdate":"usage_update","used":1000,"size":200000,"cost":{"amount":0.75,"currency":"USD"}}}}
{"id":3,"result":{"stopReason":"end_turn","usage":{"inputTokens":100,"outputTokens":50,"totalTokens":1050,"cachedReadTokens":900}}}"#;
    let (log, said, end) = play(&mut acp_with(news()), stream, |_| AgentRequestAnswer::Deny);
    assert_eq!(said[1]["params"]["sessionId"], "s1");
    assert_eq!(
        (&said[2]["params"]["prompt"][0]["text"], end),
        (&json!("only this"), Some(WorkEnd::Done))
    );
    assert_eq!((log.answer_text().as_str(), log.usage.cost_usd), ("new words", Some(0.25)));
    assert_eq!(log.context.and_then(|own| own.size_tokens), Some(200_000));
}

#[test]
fn a_cli_that_cannot_load_a_session_begins_another() {
    let stream = r#"{"id":1,"result":{"agentCapabilities":{}}}"#;
    let (_, said, _) = play(&mut acp_with(news()), stream, |_| AgentRequestAnswer::Deny);
    assert_eq!(said[1]["method"], "session/new");
}

#[test]
fn claude_code_tells_the_cost_of_the_run_and_what_is_in_its_memory() {
    let stream = r#"{"type":"system","subtype":"init","session_id":"s1","model":"m"}
{"type":"assistant","message":{"id":"a","model":"m","content":[],"usage":{"input_tokens":10,"cache_creation_input_tokens":100,"cache_read_input_tokens":1000,"output_tokens":5}}}
{"type":"assistant","parent_tool_use_id":"t","message":{"id":"b","model":"small","content":[],"usage":{"input_tokens":1,"output_tokens":1}}}
{"type":"result","is_error":false,"result":"Done","total_cost_usd":0.75,"usage":{"input_tokens":10,"output_tokens":5},"modelUsage":{"m":{"contextWindow":200000},"small":{"contextWindow":9}}}"#;
    let ceiling = PermissionCeiling::WorkspaceWrite;
    let mut dialogue =
        ClaudeCodeDialogue::new(tools(), "only this".to_owned(), Vec::new(), ceiling, 0.5);
    let (log, _, _) = play(&mut dialogue, stream, |_| AgentRequestAnswer::Deny);
    let context = log.context.expect("context");
    assert_eq!((context.used_tokens, context.size_tokens), (1115, Some(200_000)));
    assert_eq!((log.usage.cost_usd, log.session), (Some(0.25), Some(("s1".to_owned(), true))));
}

#[test]
fn each_cli_gets_the_pictures_its_own_way() {
    let image = || SeenImage { media_type: "image/png", data: "iVBO".to_owned() };
    let ceiling = PermissionCeiling::ReadOnly;
    let mut own = ClaudeCodeDialogue::new(tools(), "do it".to_owned(), vec![image()], ceiling, 0.0);
    let said: Value = serde_json::from_str(&own.open()[0]).expect("json");
    let content = &said["message"]["content"];
    assert_eq!(content[0]["source"]["media_type"], "image/png");
    assert_eq!(content[1], json!({ "type": "text", "text": "do it" }));

    let created = r#"{"id":1,"result":{}}
{"id":2,"result":{"sessionId":"s1","thread":{"id":"s1"}}}"#;
    let session = AcpSession {
        folder: "/work".to_owned(),
        prompt: "do it".to_owned(),
        images: vec![image()],
        ceiling,
        memory: AgentMemory::Begin,
    };
    let mut own = AcpDialogue::new(tools(), session);
    let (_, said, _) = play(&mut own, created, |_| AgentRequestAnswer::Deny);
    let prompt = &said.last().expect("prompt")["params"]["prompt"];
    assert_eq!(prompt[0], json!({ "type": "image", "mimeType": "image/png", "data": "iVBO" }));
    assert_eq!(prompt[1]["text"], "do it");

    let thread = CodexThread {
        folder: "/work".to_owned(),
        prompt: "do it".to_owned(),
        images: vec!["/kept/one".to_owned()],
        model: None,
        instructions: None,
        ceiling,
        memory: AgentMemory::Begin,
    };
    let mut own = CodexAppServerDialogue::new(tools(), thread);
    let (_, said, _) = play(&mut own, created, |_| AgentRequestAnswer::Deny);
    let input = &said.last().expect("turn")["params"]["input"];
    assert_eq!(input[0], json!({ "type": "localImage", "path": "/kept/one" }));
    assert_eq!(input[1]["text"], "do it");
}
