//! Brings what earlier builds spread over many files into the database, once.
//!
//! The old files are read and never changed, so they remain as a copy; only the folder of each
//! project takes its new name afterwards. A file that cannot be read
//! is reported and skipped: it must not keep the app from opening.

use std::path::{Path, PathBuf};

use application::shared::ports::PortError;
use domain::PROJECT_DIR;
use rusqlite::types::Value as SqlValue;
use rusqlite::{Connection, OpenFlags, TransactionBehavior, params, params_from_iter};
use serde_json::Value;
use tracing::{info, warn};

use super::database_file::Database;
use super::records::put;
use crate::shared::previous_name::{PREVIOUS_PROJECT_DIR, adopt_project_dir};

/// Marks what was already brought in.
const IMPORTED: &str = "imported";
const MACHINE: &str = "machine";
const PROJECT: &str = "project";

/// Old databases of the configuration folder and their tables.
const DATABASES: [(&str, &[&str]); 11] = [
    ("agent_profiles.db", &["agent_profiles"]),
    ("approvals.db", &["interactive_approvals"]),
    ("automations.db", &["event_triggers", "scheduled_routines", "automation_runs"]),
    ("durable_sessions.db", &["session_checkpoints", "side_chat_messages", "session_behavior"]),
    ("journal.db", &["journal_entries"]),
    ("label_groups.db", &["label_groups"]),
    ("stage_hook_executions.db", &["stage_hook_executions"]),
    ("stage_hooks.db", &["stage_hooks"]),
    ("vault_metadata.db", &["vault_secret_metadata"]),
    ("verification_gates.db", &["verification_gates"]),
    ("verification_runs.db", &["verification_runs"]),
];

/// Values that changed their name since they were stored.
const RENAMES: &str = "
    UPDATE journal_entries SET stage = 'specify' WHERE stage = 'refinement';
    UPDATE interactive_approvals SET stage = 'specify' WHERE stage = 'refinement';
    UPDATE stage_hooks SET stage = 'specify' WHERE stage = 'refinement';
    UPDATE stage_hook_executions SET stage = 'specify' WHERE stage = 'refinement';
    UPDATE verification_gates SET stage = 'specify' WHERE stage = 'refinement';
    UPDATE verification_runs SET stage = 'specify' WHERE stage = 'refinement';
    UPDATE event_triggers SET stage_filter = 'specify' WHERE stage_filter = 'refinement';
    UPDATE event_triggers SET event_kind = 'card_stage_changed'
        WHERE event_kind IN ('card_moved', 'card_step_transitioned');
    UPDATE agent_profiles
        SET stage_bindings_json = replace(stage_bindings_json, '\"refinement\"', '\"specify\"');
";

const RENAME_WORKTREES: &str = "
    UPDATE records SET body = replace(body, ?2 || '/', ?3 || '/')
    WHERE scope = ?1 AND kind IN ('worktree', 'worktree_spec') AND instr(body, ?2 || '/')";

/// The folder in the user's home that earlier builds used next to the configuration folder.
#[must_use]
pub fn previous_home_dir() -> Option<PathBuf> {
    dirs::home_dir().map(|home| home.join(PREVIOUS_PROJECT_DIR))
}

/// Imports the files of this machine, and those of each registered project whose folder is there.
/// `other_dir` is a second folder that earlier builds used next to `config_dir`.
pub async fn import_previous_storage(
    database: &Database,
    config_dir: &Path,
    other_dir: Option<PathBuf>,
) -> Result<(), PortError> {
    let (database, config_dir) = (database.clone(), config_dir.to_owned());
    tokio::task::spawn_blocking(move || {
        let mut conn = database.open()?;
        import_machine(&mut conn, &config_dir, other_dir.as_deref())?;
        import_projects(&mut conn)
    })
    .await
    .map_err(|e| PortError::Repository(format!("import task: {e}")))?
}

fn import_machine(
    conn: &mut Connection,
    config_dir: &Path,
    other_dir: Option<&Path>,
) -> Result<(), PortError> {
    once(conn, "", MACHINE, |conn| {
        for (file, tables) in DATABASES {
            let path = config_dir.join(file);
            if path.is_file() {
                copy_tables(conn, &path, tables)?;
            }
        }
        conn.execute_batch(RENAMES).map_err(|e| failed(&e))?;
        let file = |name: &str| {
            let dirs = [Some(config_dir), other_dir];
            dirs.into_iter().flatten().map(|dir| dir.join(name)).find_map(|path| read_json(&path))
        };
        put_list(conn, "project", "", &file("projects.json").unwrap_or_default()["projects"])?;
        let devices = file("devices.json").unwrap_or_default();
        put_list(conn, "device", "", &devices["devices"])?;
        if devices["pairing"].is_object() {
            put(conn, "pairing", "", "active", &devices["pairing"].to_string())?;
        }
        let push = file("push_subscriptions.json").unwrap_or_default();
        put_list(conn, "push_subscription", "", &push["subscriptions"])?;
        let acks = file("attention_acks.json").unwrap_or_default();
        put_map(conn, "attention_ack", &acks["acknowledged_at_unix_ms"])?;
        put_map(conn, "mcp_check", &file("mcp_checks.json").unwrap_or_default())?;
        put_map(conn, "mcp_session", &file("mcp_sessions.json").unwrap_or_default())?;
        if let Some(other) = other_dir {
            copy_if_missing(&other.join("mcp.json"), &config_dir.join("mcp.json"))?;
        }
        Ok(())
    })
}

fn import_projects(conn: &mut Connection) -> Result<(), PortError> {
    let projects: Vec<(String, String)> = conn
        .prepare(
            "SELECT id, json_extract(body, '$.path') FROM records
             WHERE kind = 'project' AND json_type(body, '$.path') = 'text'",
        )
        .and_then(|mut rows| rows.query_map([], |row| Ok((row.get(0)?, row.get(1)?)))?.collect())
        .map_err(|e| failed(&e))?;
    for (project, path) in projects {
        let root = Path::new(&path);
        let dirs = [PREVIOUS_PROJECT_DIR, PROJECT_DIR].map(|dir| root.join(dir));
        // A disk that is not connected now is read when it comes back.
        let Some(dir) = dirs.iter().find(|dir| dir.is_dir()) else { continue };
        once(conn, PROJECT, &project, |conn| import_project(conn, &project, dir))?;
        // One project that cannot be renamed must not keep the app from opening.
        if let Err(error) = adopt_project_dir(root) {
            warn!(project, %error, "project folder keeps its previous name");
        }
        if root.join(PROJECT_DIR).is_dir() {
            conn.execute(RENAME_WORKTREES, params![project, PREVIOUS_PROJECT_DIR, PROJECT_DIR])
                .map_err(|e| failed(&e))?;
        }
    }
    Ok(())
}

fn import_project(conn: &Connection, project: &str, dir: &Path) -> Result<(), PortError> {
    for session in read_folder(&dir.join("sessions")) {
        // The folder may have come from another machine, with sessions of another registration.
        if session["project_id"] == project {
            put_one(conn, "agent_session", project, "id", &session)?;
        }
    }
    for worktree in read_folder(&dir.join("flow/worktrees")) {
        put_one(conn, "worktree", project, "card_id", &worktree)?;
    }
    for spec in read_folder(&dir.join("flow/worktree_specs")) {
        put_one(conn, "worktree_spec", project, "card_id", &spec)?;
    }
    let metrics = std::fs::read_to_string(dir.join("quality/metrics.jsonl")).unwrap_or_default();
    for metric in metrics.lines().filter_map(|line| serde_json::from_str(line).ok()) {
        put_one(conn, "session_metric", project, "id", &metric)?;
    }
    Ok(())
}

/// Runs an import in one transaction, unless it was done before by this or another process.
fn once(
    conn: &mut Connection,
    scope: &str,
    id: &str,
    import: impl FnOnce(&Connection) -> Result<(), PortError>,
) -> Result<(), PortError> {
    if was_imported(conn, scope, id)? {
        return Ok(());
    }
    let change =
        conn.transaction_with_behavior(TransactionBehavior::Immediate).map_err(|e| failed(&e))?;
    if was_imported(&change, scope, id)? {
        return Ok(());
    }
    import(&change)?;
    put(&change, IMPORTED, scope, id, "true")?;
    change.commit().map_err(|e| failed(&e))?;
    info!(scope, id, "earlier storage imported");
    Ok(())
}

fn was_imported(conn: &Connection, scope: &str, id: &str) -> Result<bool, PortError> {
    conn.prepare("SELECT 1 FROM records WHERE kind = ?1 AND scope = ?2 AND id = ?3")
        .and_then(|mut rows| rows.exists(params![IMPORTED, scope, id]))
        .map_err(|e| failed(&e))
}

fn copy_tables(conn: &Connection, path: &Path, tables: &[&str]) -> Result<(), PortError> {
    let old = match Connection::open_with_flags(path, OpenFlags::SQLITE_OPEN_READ_ONLY) {
        Ok(old) => old,
        Err(error) => {
            warn!(path = %path.display(), %error, "skip unreadable database");
            return Ok(());
        }
    };
    for table in tables {
        let own = columns(conn, table).map_err(|e| failed(&e))?;
        match read_table(&old, table, &own) {
            Ok((names, rows)) => insert_rows(conn, table, &names, rows)?,
            Err(error) => warn!(path = %path.display(), table, %error, "skip unreadable table"),
        }
    }
    Ok(())
}

fn columns(conn: &Connection, table: &str) -> rusqlite::Result<Vec<String>> {
    conn.prepare("SELECT name FROM pragma_table_info(?1)")?
        .query_map([table], |row| row.get(0))?
        .collect()
}

type Rows = (Vec<String>, Vec<Vec<SqlValue>>);

/// Rows of an old table, with the columns that the new one still has.
fn read_table(old: &Connection, table: &str, own: &[String]) -> rusqlite::Result<Rows> {
    let mut names = columns(old, table)?;
    names.retain(|name| own.contains(name));
    if names.is_empty() {
        return Ok((names, Vec::new()));
    }
    let mut rows = old.prepare(&format!("SELECT {} FROM {table}", names.join(", ")))?;
    let rows = rows
        .query_map([], |row| (0..names.len()).map(|column| row.get(column)).collect())?
        .collect::<rusqlite::Result<_>>()?;
    Ok((names, rows))
}

fn insert_rows(
    conn: &Connection,
    table: &str,
    names: &[String],
    rows: Vec<Vec<SqlValue>>,
) -> Result<(), PortError> {
    if rows.is_empty() {
        return Ok(());
    }
    let marks = vec!["?"; names.len()].join(", ");
    let sql = format!("INSERT INTO {table} ({}) VALUES ({marks})", names.join(", "));
    let mut insert = conn.prepare(&sql).map_err(|e| failed(&e))?;
    // The first vault table kept global secrets without a project instead of with an empty one.
    let project = names.iter().position(|name| table.starts_with("vault") && name == "project_id");
    for mut row in rows {
        if let Some(column) = project
            && row[column] == SqlValue::Null
        {
            row[column] = SqlValue::Text(String::new());
        }
        if let Err(error) = insert.execute(params_from_iter(row)) {
            warn!(table, %error, "skip row");
        }
    }
    Ok(())
}

fn put_list(conn: &Connection, kind: &str, scope: &str, list: &Value) -> Result<(), PortError> {
    list.as_array().into_iter().flatten().try_for_each(|own| put_one(conn, kind, scope, "id", own))
}

fn put_map(conn: &Connection, kind: &str, map: &Value) -> Result<(), PortError> {
    let mut entries = map.as_object().into_iter().flatten();
    entries.try_for_each(|(id, body)| put(conn, kind, "", id, &body.to_string()))
}

fn put_one(
    conn: &Connection,
    kind: &str,
    scope: &str,
    key: &str,
    body: &Value,
) -> Result<(), PortError> {
    let Some(id) = body[key].as_str() else {
        warn!(kind, "skip record without id");
        return Ok(());
    };
    put(conn, kind, scope, id, &body.to_string())
}

fn read_json(path: &Path) -> Option<Value> {
    let bytes = std::fs::read(path).ok()?;
    serde_json::from_slice(&bytes)
        .inspect_err(|error| warn!(path = %path.display(), %error, "skip unreadable file"))
        .ok()
}

fn read_folder(dir: &Path) -> Vec<Value> {
    let entries = std::fs::read_dir(dir).into_iter().flatten().flatten().map(|own| own.path());
    let mut files: Vec<_> =
        entries.filter(|path| path.extension().is_some_and(|own| own == "json")).collect();
    files.sort();
    files.iter().filter_map(|path| read_json(path)).collect()
}

fn copy_if_missing(from: &Path, to: &Path) -> Result<(), PortError> {
    if from.is_file() && !to.exists() {
        std::fs::copy(from, to)
            .map_err(|e| PortError::Io(format!("copy {}: {e}", from.display())))?;
    }
    Ok(())
}

fn failed(error: &rusqlite::Error) -> PortError {
    PortError::Repository(format!("import: {error}"))
}

#[cfg(test)]
#[path = "previous_storage_tests.rs"]
mod tests;
