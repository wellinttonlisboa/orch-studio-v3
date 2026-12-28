use std::path::Path;
use std::sync::Arc;
use std::time::Duration;

use application::usage::ports::{CliHistory, LedgerEntry, UsageLedger, WorkFolder};
use domain::TokenCounts;
use serde_json::{Value, json};
use tempfile::TempDir;

use super::{HistoryFolders, LocalCliHistory};
use crate::shared::database::Database;
use crate::system::SystemClock;
use crate::usage::SqliteUsageLedger;

/// Not in any table: what was said must stay in the files.
const SAID: &str = "a secret of the person";

struct World {
    dir: TempDir,
    database: Database,
    history: LocalCliHistory,
}

impl World {
    fn new() -> Self {
        let dir = tempfile::tempdir().expect("temp");
        let database = Database::in_dir(dir.path());
        let folders = HistoryFolders {
            claude_code: vec![dir.path().join("claude")],
            codex: vec![dir.path().join("codex"), dir.path().join("missing")],
        };
        let history = LocalCliHistory::new(database.clone(), folders, None, Arc::new(SystemClock));
        Self { dir, database, history }
    }

    /// Adds text to a session.
    fn write(&self, file: &str, text: &str) {
        use std::io::Write;
        let path = self.dir.path().join(file);
        std::fs::create_dir_all(path.parent().expect("parent")).expect("folder");
        let mut file =
            std::fs::OpenOptions::new().create(true).append(true).open(path).expect("open");
        file.write_all(text.as_bytes()).expect("write");
    }

    async fn read(&self) -> Vec<LedgerEntry> {
        self.history.read_news(false);
        while self.history.status().await.expect("status").reading {
            tokio::time::sleep(Duration::from_millis(5)).await;
        }
        SqliteUsageLedger::new(self.database.clone()).since(0).await.expect("since")
    }
}

fn lines(rows: &[Value]) -> String {
    let lines: Vec<String> = rows.iter().map(Value::to_string).collect();
    lines.join("\n") + "\n"
}

fn claude(id: &str, at: &str, output: u32) -> Value {
    json!({
        "type": "assistant", "timestamp": format!("2026-12-27T{at}Z"), "cwd": "/code/shop",
        "sessionId": "one", "entrypoint": "cli",
        "message": {
            "id": id, "model": "claude-opus-5-6", "content": [{ "type": "text", "text": SAID }],
            "usage": {
                "input_tokens": 10, "cache_creation_input_tokens": 100,
                "cache_read_input_tokens": 1_000, "output_tokens": output,
                "cache_creation": { "ephemeral_1h_input_tokens": 60, "ephemeral_5m_input_tokens": 40 },
            },
        },
    })
}

fn total(entries: &[LedgerEntry]) -> TokenCounts {
    let tokens = entries.iter().filter_map(|own| own.record.tokens);
    tokens.fold(TokenCounts::default(), TokenCounts::plus)
}

#[tokio::test]
async fn each_answer_of_claude_code_counts_once() {
    let world = World::new();
    let asked = json!({ "type": "user", "timestamp": "2026-12-27T10:00:00Z", "message": { "content": SAID } });
    // The CLI writes an answer once for each block, and the first time before its end.
    let first =
        [asked, claude("a", "10:00:05Z".trim_end_matches('Z'), 1), claude("a", "10:00:06", 20)];
    world.write("claude/shop/one.jsonl", &lines(&first));
    let once = TokenCounts { input: 10, cached: 1_000, written: 40, written_long: 60, output: 20 };
    let entries = world.read().await;
    assert_eq!((entries.len(), total(&entries)), (1, once));
    assert_eq!(entries[0].folder, Some(WorkFolder::Path("/code/shop".to_owned())));

    // A line that is still being written waits, and a copy of the session is not another one.
    let next = lines(&[claude("b", "11:00:00", 20)]);
    let (begin, end) = next.split_at(40);
    world.write("claude/shop/one.jsonl", begin);
    world.write("claude/shop/copy.jsonl", &lines(&first));
    assert_eq!(total(&world.read().await), once);
    world.write("claude/shop/one.jsonl", end);
    let entries = world.read().await;
    assert_eq!((entries.len(), total(&entries)), (2, once.plus(once)));
    assert_eq!(world.history.status().await.expect("status").sessions, 1);
}

#[tokio::test]
async fn codex_counts_by_answer_or_by_the_sums_of_earlier_versions() {
    let world = World::new();
    let row = |kind: &str, payload: Value| json!({ "timestamp": "2026-12-27T10:00:00Z", "type": kind, "payload": payload });
    let usage = |times: u32| json!({ "input_tokens": 1_000 * times, "cached_input_tokens": 900 * times, "output_tokens": 50 * times });
    let start =
        |id: &str| row("session_meta", json!({ "id": id, "cwd": "/code/api", "source": "cli" }));
    let turn = row("turn_context", json!({ "cwd": "/code/api", "model": "gpt-5.2-codex" }));
    let sum = |times: u32| {
        let info = json!({ "total_token_usage": usage(times), "last_token_usage": usage(1) });
        row("event_msg", json!({ "type": "token_count", "info": info }))
    };
    let answer = |id: &str| {
        row(
            "token_usage_record",
            json!({ "response_id": id, "model": "gpt-5.2-codex", "usage": usage(1) }),
        )
    };
    let said = row("response_item", json!({ "type": "message", "content": SAID }));
    let new = [start("new"), turn.clone(), said, answer("1"), sum(1), answer("2"), sum(2)];
    world.write("codex/2026/12/27/rollout-new.jsonl", &lines(&new));
    let each = TokenCounts { input: 100, cached: 900, output: 50, ..TokenCounts::default() };
    let entries = world.read().await;
    assert_eq!(total(&entries), each.plus(each));
    assert_eq!(entries[0].record.model.as_deref(), Some("gpt-5.2-codex"));

    // The same sums come again when nothing was consumed.
    let old = [start("old"), turn, sum(3), sum(3), sum(4)];
    world.write("codex/2026/01/01/rollout-old.jsonl", &lines(&old));
    assert_eq!(total(&world.read().await), each.plus(each).plus(each).plus(each));
}

#[tokio::test]
async fn nothing_that_was_said_is_kept_and_everything_can_be_erased() {
    let world = World::new();
    world.write("claude/shop/one.jsonl", &lines(&[claude("a", "10:00:00", 20)]));
    world.write("claude/shop/broken.jsonl", "not json \"usage\"\n{}\n");
    assert_eq!(world.read().await.len(), 1);
    let holds = |path: &Path| {
        let bytes = std::fs::read(path).unwrap_or_default();
        bytes.windows(SAID.len()).any(|own| own == SAID.as_bytes())
    };
    let path = world.database.path().to_owned();
    assert!(!holds(&path) && !holds(&path.with_extension("db-wal")));

    world.history.forget().await.expect("forget");
    let ledger = SqliteUsageLedger::new(world.database.clone());
    assert!(ledger.since(0).await.expect("since").is_empty());
    assert_eq!(world.history.status().await.expect("status").sessions, 0);
    assert!(world.dir.path().join("claude/shop/one.jsonl").exists());
    // A new yes reads it all again.
    assert_eq!(world.read().await.len(), 1);
}
