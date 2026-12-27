//! The fixtures follow the formats that each maker documents, and cover every kind of item. The ones
//! in `recorded` are what the real CLIs wrote against a model that answers from a script: Claude Code
//! 2.1, Codex 0.180, Gemini CLI 0.74, and OpenCode 1.19.

use std::path::Path;

use domain::{AgentItemKind, AgentItemState, AgentOutputLog, PlanStepState, UsageCoverage};

use super::{
    AgentOutputReader, ClaudeCodeReader, CodexAppServerReader, CodexCliReader, CursorCliReader,
    GeminiCliReader, OpenCodeReader, PlainTextReader, ToolNames, read_all,
};

fn tools() -> ToolNames {
    ToolNames::new(Path::new("/work"), vec!["docs".to_owned()])
}

/// One line for each item, as short as it can say everything.
fn show(log: &AgentOutputLog) -> Vec<String> {
    let mark = |state| match state {
        AgentItemState::Completed => '+',
        AgentItemState::Failed => '!',
        AgentItemState::Declined => 'x',
        AgentItemState::InProgress => '~',
        AgentItemState::Interrupted => '/',
    };
    log.items
        .iter()
        .map(|item| {
            let what = match &item.kind {
                AgentItemKind::Message { text } => format!("say {text}"),
                AgentItemKind::Reasoning { text } => format!("think {text}"),
                AgentItemKind::Plan { steps } => {
                    steps.iter().fold("plan".to_owned(), |line, step| {
                        let done = match step.state {
                            PlanStepState::Completed => "done",
                            PlanStepState::InProgress => "now",
                            PlanStepState::Pending => "next",
                        };
                        format!("{line} {}:{done}", step.text)
                    })
                }
                AgentItemKind::Command { command, exit_code } => {
                    format!("run {command} = {exit_code:?}")
                }
                AgentItemKind::FileChange { files } => {
                    files.iter().fold("change".to_owned(), |line, file| {
                        let (kind, first) = (file.kind.as_str(), file.lines.first());
                        let place = first.and_then(|line| line.number);
                        format!(
                            "{line} {kind} {} {:?} {:?} {place:?}",
                            file.path, file.added, file.removed
                        )
                    })
                }
                AgentItemKind::FileRead { path } => format!("read {path}"),
                AgentItemKind::Search { query } => format!("search {query}"),
                AgentItemKind::Web { query } => format!("web {query}"),
                AgentItemKind::McpTool { server, tool } => format!("mcp {server}/{tool}"),
                AgentItemKind::Subagent { task } => format!("agent {task}"),
                AgentItemKind::Tool { name, subject } => format!("tool {name} {subject}"),
                AgentItemKind::Question { texts } => format!("ask {}", texts.join(" ")),
                AgentItemKind::ContextCompaction => "compaction".to_owned(),
                AgentItemKind::Error { message } => format!("error {message}"),
                AgentItemKind::Unknown { line } => format!("? {line}"),
            };
            let inside = if item.parent_id.is_some() { "  " } else { "" };
            format!("{inside}{} {what}", mark(item.state))
        })
        .collect()
}

fn usage(log: &AgentOutputLog) -> (Option<u64>, Option<u64>, Option<u64>, Option<u64>) {
    let own = log.usage;
    (own.input_tokens, own.cached_input_tokens, own.output_tokens, own.reasoning_tokens)
}

#[test]
fn claude_code() {
    let log = read_all(
        Box::new(ClaudeCodeReader::new(tools())),
        include_str!("fixtures/claude_code.jsonl"),
    );
    assert_eq!(
        show(&log),
        [
            "+ think Look first",
            "+ say I will look.",
            "+ read src/a.rs",
            "~ plan Read:done Edit:now",
            "+ change modified src/a.rs Some(1) Some(1) Some(7)",
            "! run cargo test = Some(101)",
            "x run git push = None",
            "+ mcp docs/get-page",
            "+ agent Check style",
            "  + search fn ",
            "+ compaction",
            "+ say Done.",
        ]
    );
    assert_eq!(usage(&log), (Some(116), Some(3200), Some(80), None));
    assert_eq!((log.usage.cost_usd, log.usage.coverage()), (Some(0.25), UsageCoverage::Complete));
    assert_eq!(log.model.as_deref(), Some("claude-sonnet-5-6"));
    assert_eq!((log.answer_text().as_str(), log.limit), ("Done.", None));
}

#[test]
fn claude_code_counts_while_it_works_and_tells_a_limit() {
    let lines: Vec<_> = include_str!("fixtures/claude_code.jsonl").lines().collect();
    let half = lines[..lines.len() - 1].join("\n");
    let log = read_all(Box::new(ClaudeCodeReader::new(tools())), &half);
    // Three messages, each counted once.
    assert_eq!(usage(&log), (Some(116), Some(3200), Some(80), None));
    assert_eq!(log.usage.coverage(), UsageCoverage::Partial);

    let limit = r#"{"type":"rate_limit_event","rate_limit_info":{"status":"rejected","resetsAt":1767225600}}
{"type":"result","subtype":"success","is_error":true,"result":"You've hit your limit","usage":{}}"#;
    let log = read_all(Box::new(ClaudeCodeReader::new(tools())), limit);
    assert!(log.limit.is_some() && log.items.is_empty(), "{log:?}");
}

#[test]
fn codex() {
    let log =
        read_all(Box::new(CodexCliReader::new(tools())), include_str!("fixtures/codex_cli.jsonl"));
    assert_eq!(
        show(&log),
        [
            "+ think **Scanning**",
            "! run npm test = Some(1)",
            "~ plan Read:done Edit:next",
            "+ change modified src/a.ts None None None created src/b.ts None None None",
            "+ mcp docs/get-page",
            "x run git push = None",
            "+ web codex",
            "+ say Working.",
            "+ say Done.",
        ]
    );
    assert_eq!(log.items[1].output, "1 failed\n");
    assert_eq!(usage(&log), (Some(100), Some(900), Some(50), Some(10)));
    assert_eq!(log.usage.coverage(), UsageCoverage::Partial);
    assert_eq!(log.answer_text(), "Done.");
}

#[test]
fn cursor() {
    let log = read_all(
        Box::new(CursorCliReader::new(tools())),
        include_str!("fixtures/cursor_cli.jsonl"),
    );
    assert_eq!(
        show(&log),
        [
            "+ think Look first",
            "+ say I will look.",
            "+ read README.md",
            "+ change modified a.py Some(1) Some(1) Some(3)",
            "! run pytest = Some(1)",
            "x run git push = None",
            "+ mcp docs/get-page",
            "~ plan Read:done Edit:now",
            "+ say Done.",
        ]
    );
    assert_eq!(usage(&log), (Some(100), Some(900), Some(50), None));
}

#[test]
fn gemini() {
    let log = read_all(
        Box::new(GeminiCliReader::new(tools())),
        include_str!("fixtures/gemini_cli.jsonl"),
    );
    assert_eq!(
        show(&log),
        [
            "+ say I will look.",
            "+ run npm test = None",
            "+ change modified a.ts Some(1) Some(1) None",
            "x mcp docs/get-page",
            "+ say Done.",
        ]
    );
    assert_eq!(usage(&log), (Some(100), Some(900), Some(50), None));
    assert_eq!(log.answer_text(), "I will look.\n\nDone.");
}

#[test]
fn open_code() {
    let log =
        read_all(Box::new(OpenCodeReader::new(tools())), include_str!("fixtures/open_code.jsonl"));
    assert_eq!(
        show(&log),
        [
            "+ think Look first",
            "+ say I will look.",
            "+ run ls = Some(0)",
            "+ change modified a.ts Some(1) Some(1) Some(4)",
            "x mcp docs/get-page",
            "+ say Done.",
        ]
    );
    assert_eq!(usage(&log), (Some(100), Some(900), Some(50), Some(10)));
    assert_eq!(log.usage.coverage(), UsageCoverage::Complete);
}

#[test]
fn plain_text_keeps_its_paragraphs_and_loses_its_colors() {
    let text = "\u{1b}[38;5;141m> \u{1b}[0mHi\nthere\n\n\nBye\n";
    let log = read_all(Box::new(PlainTextReader::default()), text);
    assert_eq!(show(&log), ["+ say > Hi\nthere", "+ say Bye"]);
    assert_eq!(log.answer_text(), "> Hi\nthere\n\n\nBye");
    assert_eq!(log.usage.coverage(), UsageCoverage::Unavailable);
}

#[test]
fn a_line_that_no_reader_knows_is_kept_and_nothing_breaks() {
    let readers: [Box<dyn AgentOutputReader>; 5] = [
        Box::new(ClaudeCodeReader::new(tools())),
        Box::new(CodexCliReader::new(tools())),
        Box::new(CursorCliReader::new(tools())),
        Box::new(GeminiCliReader::new(tools())),
        Box::new(OpenCodeReader::new(tools())),
    ];
    let lines = "warning: old version\n\n{\"type\":\"brand_new\"}\n[1]\n{\"type\":\"result\"}\n{}";
    for reader in readers {
        let log = read_all(reader, lines);
        let kept = show(&log);
        assert!(kept.contains(&"+ ? warning: old version".to_owned()), "{kept:?}");
        assert!(kept.contains(&"+ ? {\"type\":\"brand_new\"}".to_owned()), "{kept:?}");
        // An older CLI that ignores the format still gives its answer.
        assert!(log.answer_text().contains("warning: old version"), "{log:?}");
    }
}

#[test]
fn what_the_real_clis_write() {
    let shown = |reader: Box<dyn AgentOutputReader>, stream: &str| {
        let log = read_all(reader, stream);
        assert_eq!(log.usage.input_tokens.is_some(), log.usage.output_tokens.is_some());
        assert!(log.usage.input_tokens.is_some(), "{log:?}");
        show(&log)
    };
    assert_eq!(
        shown(
            Box::new(ClaudeCodeReader::new(tools())),
            include_str!("fixtures/recorded/claude_code.jsonl")
        ),
        [
            "+ say I will look.",
            "+ read a.rs",
            "x change modified a.rs Some(1) Some(1) None",
            "x change created n.rs Some(1) Some(0) Some(1)",
            "x run echo hi; exit 3 = None",
            "x run touch deny; exit 1 = None",
            "x ask Which color?",
            "+ say Done.",
        ]
    );
    assert_eq!(
        shown(
            Box::new(CodexCliReader::new(tools())),
            include_str!("fixtures/recorded/codex_exec.jsonl")
        ),
        [
            "+ say I will look.",
            "! run cat a.rs; exit 2 = Some(2)",
            "! run touch /outside/outside = None",
            "+ tool update_plan ",
            "+ tool request_user_input ",
            "+ say Done.",
        ]
    );
    assert_eq!(
        shown(
            Box::new(CodexAppServerReader::new(tools())),
            include_str!("fixtures/recorded/codex_app_server.jsonl")
        ),
        [
            "+ say I will look.",
            "! run cat a.rs; exit 2 = Some(2)",
            "x run touch /outside/outside = None",
            "+ change modified a.rs Some(1) Some(1) Some(1) created w1.rs Some(1) Some(0) Some(1)",
            "+ say Done.",
        ]
    );
    assert_eq!(
        shown(
            Box::new(GeminiCliReader::new(tools())),
            include_str!("fixtures/recorded/gemini_cli.jsonl")
        ),
        [
            "+ say I will look.",
            "+ read a.rs",
            "+ change modified a.rs Some(1) Some(1) None",
            "x run echo hi = None",
            "+ search fn",
            "+ say Done.",
        ]
    );
    assert_eq!(
        shown(
            Box::new(OpenCodeReader::new(tools())),
            include_str!("fixtures/recorded/open_code.jsonl")
        ),
        [
            "+ say I will look.",
            "+ read a.rs",
            "+ change modified a.rs Some(1) Some(1) Some(1)",
            "! run echo hi; exit 4 = Some(4)",
            "~ plan Do:now",
            "+ say Done.",
        ]
    );
}
