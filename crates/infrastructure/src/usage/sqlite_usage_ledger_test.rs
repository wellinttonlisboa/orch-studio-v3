use application::usage::ports::{LedgerEntry, UsageLedger};
use domain::{CardStage, TokenCounts, UsageWork};
use rusqlite::params;
use serde_json::json;

use super::SqliteUsageLedger;
use crate::shared::database::Database;

struct World {
    _dir: tempfile::TempDir,
    database: Database,
}

impl World {
    fn new() -> Self {
        let dir = tempfile::tempdir().expect("temp");
        let database = Database::in_dir(dir.path());
        Self { _dir: dir, database }
    }

    /// Writes a run as the history of the runs does.
    fn run(
        &self,
        id: &str,
        provider: &str,
        status: &str,
        output: Option<u32>,
        keeper: Option<&str>,
    ) {
        let summary = json!({
            "id": id, "provider": provider, "status": status, "stage": "implement",
            "finished_at": 9_000, "model": "m",
            "usage": { "input_tokens": 10, "cached_input_tokens": 5, "output_tokens": output,
                "reasoning_tokens": 3, "cost_usd": null, "is_final": true },
        });
        let conn = self.database.open().expect("open");
        conn.execute(
            "INSERT INTO agent_runs (id, project_id, owner, started_at_unix_ms, summary, body, keeper)
             VALUES (?1, 'demo', 'card:c', 5000, ?2, '{}', ?3)
             ON CONFLICT (id) DO UPDATE SET summary = excluded.summary, keeper = excluded.keeper",
            params![id, summary.to_string(), keeper],
        )
        .expect("run");
    }

    fn session(&self, id: &str, began: i64, by_program: bool) {
        let conn = self.database.open().expect("open");
        conn.execute(
            "INSERT INTO usage_records (id, source, provider, began_at_unix_ms, at_unix_ms,
                 by_program, input, cached, written, written_long, output)
             VALUES (?1, 'cli', 'claude_code', ?2, ?2, ?3, 1, 0, 0, 0, 0)",
            params![id, began, by_program],
        )
        .expect("session");
    }

    async fn entries(&self) -> Vec<LedgerEntry> {
        SqliteUsageLedger::new(self.database.clone()).since(0).await.expect("since")
    }
}

#[tokio::test]
async fn a_run_is_counted_when_it_ends_however_it_ends() {
    let world = World::new();
    world.run("a", "opencode", "running", Some(1), Some("app"));
    assert!(world.entries().await.is_empty());
    world.run("a", "opencode", "cancelled", Some(20), None);
    // Writing it again does not count it again.
    world.run("a", "opencode", "cancelled", Some(20), None);
    let [entry] = &world.entries().await[..] else { panic!("one") };
    let tokens = TokenCounts { input: 10, cached: 5, output: 23, ..TokenCounts::default() };
    assert_eq!(entry.record.tokens, Some(tokens));
    assert_eq!(entry.record.at_unix_ms, 9_000);
    assert!(
        matches!(&entry.record.work, UsageWork::Card(id, Some(CardStage::Implement)) if id.as_str() == "c")
    );

    // It stays after the history lets the run go. One that never answered is not there.
    world.database.open().expect("open").execute("DELETE FROM agent_runs", []).expect("delete");
    world.run("b", "kiro", "failed", None, None);
    assert_eq!(world.entries().await.len(), 1);
}

#[tokio::test]
async fn a_session_that_is_a_run_of_the_app_is_not_counted_twice() {
    let world = World::new();
    // The run goes from 5000 to 9000.
    world.run("a", "claude_code", "completed", Some(20), None);
    world.session("of-the-run", 5_800, true);
    world.session("of-the-person", 5_800, false);
    world.session("of-a-later-script", 20_000, true);
    assert_eq!(world.entries().await.len(), 3);
    // While another run works, its session waits for the end.
    world.run("b", "claude_code", "running", None, Some("app"));
    assert_eq!(world.entries().await.len(), 2);
}

#[tokio::test]
async fn runs_of_before_the_usage_was_kept_are_counted() {
    let world = World::new();
    world.run("a", "claude_code", "completed", Some(20), None);
    world.run("b", "claude_code", "running", Some(1), Some("app"));
    let conn = world.database.open().expect("open");
    conn.execute_batch(
        "DROP TRIGGER usage_of_a_run; DROP TRIGGER usage_of_a_new_run; DROP VIEW ended_runs_usage;
         DROP TABLE usage_records; DROP TABLE usage_answers; DROP TABLE usage_history_files;",
    )
    .expect("as before");
    conn.execute_batch(include_str!("schema.sql")).expect("upgrade");
    drop(conn);
    let entries = world.entries().await;
    assert_eq!(entries.len(), 1);
    assert_eq!(entries[0].record.provider, "claude_code");
}
