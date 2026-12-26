//! Shared SQLite schema for automations.

use std::path::Path;

use orch_application::shared::ports::PortError;
use rusqlite::Connection;

use crate::shared::{rename_first_stage, rename_stored_token};

const SCHEMA_VERSION: u32 = 2;

pub(super) fn open(path: &Path) -> Result<Connection, PortError> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)
            .map_err(|e| PortError::Repository(format!("mkdir {}: {e}", parent.display())))?;
    }
    let conn = Connection::open(path)
        .map_err(|e| PortError::Repository(format!("open sqlite {}: {e}", path.display())))?;
    conn.execute_batch(
        "
        CREATE TABLE IF NOT EXISTS automation_meta (
            key TEXT PRIMARY KEY NOT NULL,
            value TEXT NOT NULL
        );
        CREATE TABLE IF NOT EXISTS event_triggers (
            id TEXT PRIMARY KEY NOT NULL,
            project_id TEXT,
            name TEXT NOT NULL,
            event_kind TEXT NOT NULL,
            stage_filter TEXT,
            action_kind TEXT NOT NULL,
            action_payload TEXT,
            enabled INTEGER NOT NULL,
            created_at_unix_ms INTEGER NOT NULL,
            updated_at_unix_ms INTEGER NOT NULL
        );
        CREATE TABLE IF NOT EXISTS scheduled_routines (
            id TEXT PRIMARY KEY NOT NULL,
            project_id TEXT,
            name TEXT NOT NULL,
            cron_expression TEXT NOT NULL,
            action_kind TEXT NOT NULL,
            action_payload TEXT,
            enabled INTEGER NOT NULL,
            last_run_at_unix_ms INTEGER,
            next_run_at_unix_ms INTEGER,
            created_at_unix_ms INTEGER NOT NULL,
            updated_at_unix_ms INTEGER NOT NULL
        );
        CREATE TABLE IF NOT EXISTS automation_runs (
            id TEXT PRIMARY KEY NOT NULL,
            source_kind TEXT NOT NULL,
            source_id TEXT NOT NULL,
            source_name TEXT NOT NULL,
            project_id TEXT,
            action_kind TEXT NOT NULL,
            status TEXT NOT NULL,
            summary TEXT NOT NULL,
            duration_ms INTEGER NOT NULL,
            started_at_unix_ms INTEGER NOT NULL,
            finished_at_unix_ms INTEGER NOT NULL
        );
        CREATE INDEX IF NOT EXISTS idx_automation_runs_started
            ON automation_runs (started_at_unix_ms DESC);
        ",
    )
    .map_err(|e| PortError::Repository(format!("schema: {e}")))?;
    let version: i64 = conn
        .query_row(
            "SELECT CAST(value AS INTEGER) FROM automation_meta WHERE key = \'schema_version\'",
            [],
            |row| row.get(0),
        )
        .unwrap_or(0);
    if version == 1 {
        rename_first_stage(&conn, "event_triggers", "stage_filter")?;
        for old in ["card_moved", "card_step_transitioned"] {
            rename_stored_token(&conn, "event_triggers", "event_kind", old, "card_stage_changed")?;
        }
    }
    if version < i64::from(SCHEMA_VERSION) {
        conn.execute(
            "INSERT OR REPLACE INTO automation_meta (key, value) VALUES ('schema_version', ?1)",
            rusqlite::params![SCHEMA_VERSION.to_string()],
        )
        .map_err(|e| PortError::Repository(format!("meta: {e}")))?;
    }
    Ok(conn)
}

#[cfg(test)]
mod tests {
    use super::open;

    #[test]
    fn triggers_stored_before_the_single_stage_keep_working() {
        let dir = tempfile::tempdir().expect("temp");
        let path = dir.path().join("automations.db");
        let conn = open(&path).expect("open");
        conn.execute_batch(
            "UPDATE automation_meta SET value = '1' WHERE key = 'schema_version';
             INSERT INTO event_triggers VALUES
                 ('a', NULL, 'A', 'card_moved', NULL, 'notify', NULL, 1, 0, 0),
                 ('b', NULL, 'B', 'card_step_transitioned', 'refinement', 'notify', NULL, 1, 0, 0),
                 ('c', NULL, 'C', 'ci_failed', 'review', 'notify', NULL, 1, 0, 0);",
        )
        .expect("rows of version 1");
        drop(conn);

        let conn = open(&path).expect("reopen");
        let mut rows = conn
            .prepare("SELECT event_kind || ':' || COALESCE(stage_filter, '') FROM event_triggers")
            .expect("prepare");
        let rows: Vec<String> = rows
            .query_map([], |row| row.get(0))
            .expect("query")
            .collect::<Result<_, _>>()
            .expect("rows");
        assert_eq!(rows, ["card_stage_changed:", "card_stage_changed:specify", "ci_failed:review"]);
    }
}
