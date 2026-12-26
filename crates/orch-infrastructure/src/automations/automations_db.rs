//! Shared SQLite schema for automations.

use std::path::Path;

use orch_application::shared::ports::PortError;
use rusqlite::Connection;

const SCHEMA_VERSION: u32 = 1;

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
        .query_row("SELECT value FROM automation_meta WHERE key = 'schema_version'", [], |row| {
            row.get(0)
        })
        .unwrap_or(0);
    if version == 0 {
        conn.execute(
            "INSERT OR IGNORE INTO automation_meta (key, value) VALUES ('schema_version', ?1)",
            rusqlite::params![SCHEMA_VERSION.to_string()],
        )
        .map_err(|e| PortError::Repository(format!("meta: {e}")))?;
    }
    Ok(conn)
}
