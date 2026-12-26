//! SQLite durable session store (`config_dir/durable_sessions.db`).

use std::path::{Path, PathBuf};

use async_trait::async_trait;
use orch_application::agent_session::ports::{
    SessionBehaviorRepository, SessionCheckpointRepository, SideChatRepository,
};
use orch_application::shared::ports::PortError;
use orch_domain::{
    AgentSessionId, AgentSessionMessageRole, SessionCheckpoint, SessionCheckpointId,
    SessionInputMode, SessionWatchdogPolicy, SideChatMessage,
};
use rusqlite::{Connection, params};

use crate::shared::safe_project_path::guard_persistence_file_path;

const SCHEMA_VERSION: u32 = 1;

/// SQLite-backed checkpoints, side chat, and behavior settings.
pub struct SqliteSessionDurableRepository {
    db_path: PathBuf,
}

impl SqliteSessionDurableRepository {
    /// Opens at `config_dir/durable_sessions.db`.
    #[must_use]
    pub fn with_db_path(db_path: PathBuf) -> Self {
        Self { db_path }
    }
}

fn guard_db(path: &Path) -> Result<(), PortError> {
    guard_persistence_file_path(path, "durable sessions database")
}

fn open(path: &Path) -> Result<Connection, PortError> {
    guard_db(path)?;
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)
            .map_err(|e| PortError::Repository(format!("mkdir {}: {e}", parent.display())))?;
    }
    let conn = Connection::open(path)
        .map_err(|e| PortError::Repository(format!("open sqlite {}: {e}", path.display())))?;
    ensure_schema(&conn)?;
    Ok(conn)
}

fn ensure_schema(conn: &Connection) -> Result<(), PortError> {
    conn.execute_batch(
        "
        CREATE TABLE IF NOT EXISTS durable_session_meta (
            key TEXT PRIMARY KEY NOT NULL,
            value TEXT NOT NULL
        );
        CREATE TABLE IF NOT EXISTS session_checkpoints (
            id TEXT PRIMARY KEY NOT NULL,
            session_id TEXT NOT NULL,
            turn_index INTEGER NOT NULL,
            label TEXT NOT NULL,
            git_tree_sha TEXT,
            changed_files_json TEXT NOT NULL,
            created_at_unix_ms INTEGER NOT NULL
        );
        CREATE INDEX IF NOT EXISTS idx_session_checkpoints_session
            ON session_checkpoints(session_id);
        CREATE TABLE IF NOT EXISTS side_chat_messages (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            session_id TEXT NOT NULL,
            role TEXT NOT NULL,
            content TEXT NOT NULL,
            created_at_unix_ms INTEGER NOT NULL
        );
        CREATE INDEX IF NOT EXISTS idx_side_chat_session ON side_chat_messages(session_id);
        CREATE TABLE IF NOT EXISTS session_behavior (
            session_id TEXT PRIMARY KEY NOT NULL,
            quiet_after_secs INTEGER NOT NULL,
            stop_grace_secs INTEGER NOT NULL,
            input_mode TEXT NOT NULL
        );
        ",
    )
    .map_err(|e| PortError::Repository(format!("schema: {e}")))?;
    let version: String = conn
        .query_row(
            "SELECT value FROM durable_session_meta WHERE key = 'schema_version'",
            [],
            |row| row.get(0),
        )
        .unwrap_or_default();
    if version.is_empty() {
        conn.execute(
            "INSERT OR IGNORE INTO durable_session_meta (key, value) VALUES ('schema_version', ?1)",
            params![SCHEMA_VERSION.to_string()],
        )
        .map_err(|e| PortError::Repository(format!("schema version: {e}")))?;
    }
    Ok(())
}

fn parse_changed_files(json: &str) -> Result<Vec<String>, PortError> {
    serde_json::from_str(json)
        .map_err(|e| PortError::Repository(format!("changed_files json: {e}")))
}

#[async_trait]
impl SessionCheckpointRepository for SqliteSessionDurableRepository {
    async fn list(&self, session_id: &AgentSessionId) -> Result<Vec<SessionCheckpoint>, PortError> {
        let path = self.db_path.clone();
        let sid = session_id.as_str().to_owned();
        tokio::task::spawn_blocking(move || list_checkpoints_blocking(&path, &sid))
            .await
            .map_err(|e| PortError::Repository(format!("join checkpoints: {e}")))?
    }

    async fn save(&self, checkpoint: &SessionCheckpoint) -> Result<(), PortError> {
        let path = self.db_path.clone();
        let row = checkpoint.clone();
        tokio::task::spawn_blocking(move || save_checkpoint_blocking(&path, &row))
            .await
            .map_err(|e| PortError::Repository(format!("join save checkpoint: {e}")))?
    }

    async fn get(
        &self,
        session_id: &AgentSessionId,
        checkpoint_id: &SessionCheckpointId,
    ) -> Result<Option<SessionCheckpoint>, PortError> {
        let path = self.db_path.clone();
        let sid = session_id.as_str().to_owned();
        let cid = checkpoint_id.as_str().to_owned();
        tokio::task::spawn_blocking(move || get_checkpoint_blocking(&path, &sid, &cid))
            .await
            .map_err(|e| PortError::Repository(format!("join get checkpoint: {e}")))?
    }
}

#[async_trait]
impl SideChatRepository for SqliteSessionDurableRepository {
    async fn list(&self, session_id: &AgentSessionId) -> Result<Vec<SideChatMessage>, PortError> {
        let path = self.db_path.clone();
        let sid = session_id.as_str().to_owned();
        tokio::task::spawn_blocking(move || list_side_blocking(&path, &sid))
            .await
            .map_err(|e| PortError::Repository(format!("join side list: {e}")))?
    }

    async fn append(
        &self,
        session_id: &AgentSessionId,
        message: &SideChatMessage,
    ) -> Result<(), PortError> {
        let path = self.db_path.clone();
        let sid = session_id.as_str().to_owned();
        let message = message.clone();
        tokio::task::spawn_blocking(move || append_side_blocking(&path, &sid, &message))
            .await
            .map_err(|e| PortError::Repository(format!("join side append: {e}")))?
    }
}

#[async_trait]
impl SessionBehaviorRepository for SqliteSessionDurableRepository {
    async fn get(&self, session_id: &AgentSessionId) -> Result<SessionWatchdogPolicy, PortError> {
        let path = self.db_path.clone();
        let sid = session_id.as_str().to_owned();
        tokio::task::spawn_blocking(move || get_behavior_blocking(&path, &sid))
            .await
            .map_err(|e| PortError::Repository(format!("join behavior get: {e}")))?
    }

    async fn save(
        &self,
        session_id: &AgentSessionId,
        policy: SessionWatchdogPolicy,
    ) -> Result<(), PortError> {
        let path = self.db_path.clone();
        let sid = session_id.as_str().to_owned();
        tokio::task::spawn_blocking(move || save_behavior_blocking(&path, &sid, policy))
            .await
            .map_err(|e| PortError::Repository(format!("join behavior save: {e}")))?
    }
}

fn list_checkpoints_blocking(
    path: &Path,
    session_id: &str,
) -> Result<Vec<SessionCheckpoint>, PortError> {
    let conn = open(path)?;
    let mut stmt = conn
        .prepare(
            "SELECT id, session_id, turn_index, label, git_tree_sha, changed_files_json, created_at_unix_ms
             FROM session_checkpoints WHERE session_id = ?1 ORDER BY created_at_unix_ms ASC",
        )
        .map_err(|e| PortError::Repository(format!("prepare: {e}")))?;
    let rows = stmt
        .query_map(params![session_id], |row| {
            Ok((
                row.get::<_, String>(0)?,
                row.get::<_, String>(1)?,
                row.get::<_, i64>(2)?,
                row.get::<_, String>(3)?,
                row.get::<_, Option<String>>(4)?,
                row.get::<_, String>(5)?,
                row.get::<_, i64>(6)?,
            ))
        })
        .map_err(|e| PortError::Repository(format!("query: {e}")))?;
    let mut out = Vec::new();
    for row in rows {
        let (id, sid, turn_index, label, git_tree_sha, changed_json, created_at) =
            row.map_err(|e| PortError::Repository(format!("row: {e}")))?;
        let changed_files = parse_changed_files(&changed_json)?;
        let session_id =
            AgentSessionId::new(sid).map_err(|e| PortError::Repository(e.to_string()))?;
        let id = SessionCheckpointId::new(id).map_err(|e| PortError::Repository(e.to_string()))?;
        out.push(SessionCheckpoint {
            id,
            session_id,
            turn_index: turn_index as u32,
            label,
            git_tree_sha,
            changed_files,
            created_at_unix_ms: created_at,
        });
    }
    Ok(out)
}

fn save_checkpoint_blocking(path: &Path, checkpoint: &SessionCheckpoint) -> Result<(), PortError> {
    let conn = open(path)?;
    let changed_json = serde_json::to_string(&checkpoint.changed_files)
        .map_err(|e| PortError::Repository(format!("encode changed_files: {e}")))?;
    conn.execute(
        "INSERT OR REPLACE INTO session_checkpoints
            (id, session_id, turn_index, label, git_tree_sha, changed_files_json, created_at_unix_ms)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
        params![
            checkpoint.id.as_str(),
            checkpoint.session_id.as_str(),
            checkpoint.turn_index,
            checkpoint.label,
            checkpoint.git_tree_sha,
            changed_json,
            checkpoint.created_at_unix_ms,
        ],
    )
    .map_err(|e| PortError::Repository(format!("upsert checkpoint: {e}")))?;
    Ok(())
}

fn get_checkpoint_blocking(
    path: &Path,
    session_id: &str,
    checkpoint_id: &str,
) -> Result<Option<SessionCheckpoint>, PortError> {
    let conn = open(path)?;
    let mut stmt = conn
        .prepare(
            "SELECT id, session_id, turn_index, label, git_tree_sha, changed_files_json, created_at_unix_ms
             FROM session_checkpoints WHERE session_id = ?1 AND id = ?2",
        )
        .map_err(|e| PortError::Repository(format!("prepare: {e}")))?;
    let mut rows = stmt
        .query(params![session_id, checkpoint_id])
        .map_err(|e| PortError::Repository(format!("query: {e}")))?;
    let row = match rows.next() {
        Ok(Some(row)) => row,
        Ok(None) => return Ok(None),
        Err(e) => return Err(PortError::Repository(format!("row: {e}"))),
    };
    let id: String = row.get(0).map_err(|e| PortError::Repository(format!("col: {e}")))?;
    let sid: String = row.get(1).map_err(|e| PortError::Repository(format!("col: {e}")))?;
    let turn_index: i64 = row.get(2).map_err(|e| PortError::Repository(format!("col: {e}")))?;
    let label: String = row.get(3).map_err(|e| PortError::Repository(format!("col: {e}")))?;
    let git_tree_sha: Option<String> =
        row.get(4).map_err(|e| PortError::Repository(format!("col: {e}")))?;
    let changed_json: String =
        row.get(5).map_err(|e| PortError::Repository(format!("col: {e}")))?;
    let created_at: i64 = row.get(6).map_err(|e| PortError::Repository(format!("col: {e}")))?;
    let session_id_vo =
        AgentSessionId::new(sid).map_err(|e| PortError::Repository(e.to_string()))?;
    let checkpoint_id_vo =
        SessionCheckpointId::new(id).map_err(|e| PortError::Repository(e.to_string()))?;
    Ok(Some(SessionCheckpoint {
        id: checkpoint_id_vo,
        session_id: session_id_vo,
        turn_index: turn_index as u32,
        label,
        git_tree_sha,
        changed_files: parse_changed_files(&changed_json)?,
        created_at_unix_ms: created_at,
    }))
}

fn list_side_blocking(path: &Path, session_id: &str) -> Result<Vec<SideChatMessage>, PortError> {
    let conn = open(path)?;
    let mut stmt = conn
        .prepare(
            "SELECT role, content, created_at_unix_ms FROM side_chat_messages
             WHERE session_id = ?1 ORDER BY id ASC",
        )
        .map_err(|e| PortError::Repository(format!("prepare: {e}")))?;
    let rows = stmt
        .query_map(params![session_id], |row| {
            Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?, row.get::<_, i64>(2)?))
        })
        .map_err(|e| PortError::Repository(format!("query: {e}")))?;
    let mut out = Vec::new();
    for row in rows {
        let (role, content, created_at) =
            row.map_err(|e| PortError::Repository(format!("row: {e}")))?;
        let role = AgentSessionMessageRole::from_str_token(&role)
            .map_err(|e| PortError::Repository(e.to_string()))?;
        out.push(SideChatMessage { role, content, created_at_unix_ms: created_at });
    }
    Ok(out)
}

fn append_side_blocking(
    path: &Path,
    session_id: &str,
    message: &SideChatMessage,
) -> Result<(), PortError> {
    let conn = open(path)?;
    conn.execute(
        "INSERT INTO side_chat_messages (session_id, role, content, created_at_unix_ms)
         VALUES (?1, ?2, ?3, ?4)",
        params![session_id, message.role.as_str(), message.content, message.created_at_unix_ms,],
    )
    .map_err(|e| PortError::Repository(format!("insert side: {e}")))?;
    Ok(())
}

fn get_behavior_blocking(
    path: &Path,
    session_id: &str,
) -> Result<SessionWatchdogPolicy, PortError> {
    let conn = open(path)?;
    let result = conn.query_row(
        "SELECT quiet_after_secs, stop_grace_secs, input_mode FROM session_behavior WHERE session_id = ?1",
        params![session_id],
        |row| {
            Ok((
                row.get::<_, i64>(0)?,
                row.get::<_, i64>(1)?,
                row.get::<_, String>(2)?,
            ))
        },
    );
    match result {
        Ok((quiet, grace, mode)) => {
            let input_mode = SessionInputMode::from_str_token(&mode)
                .ok_or_else(|| PortError::Repository(format!("invalid input_mode: {mode}")))?;
            Ok(SessionWatchdogPolicy {
                quiet_after_secs: quiet as u32,
                stop_grace_secs: grace as u32,
                input_mode,
            })
        }
        Err(rusqlite::Error::QueryReturnedNoRows) => Ok(SessionWatchdogPolicy::default()),
        Err(e) => Err(PortError::Repository(format!("behavior get: {e}"))),
    }
}

fn save_behavior_blocking(
    path: &Path,
    session_id: &str,
    policy: SessionWatchdogPolicy,
) -> Result<(), PortError> {
    let conn = open(path)?;
    conn.execute(
        "INSERT OR REPLACE INTO session_behavior (session_id, quiet_after_secs, stop_grace_secs, input_mode)
         VALUES (?1, ?2, ?3, ?4)",
        params![
            session_id,
            policy.quiet_after_secs,
            policy.stop_grace_secs,
            policy.input_mode.as_str(),
        ],
    )
    .map_err(|e| PortError::Repository(format!("behavior save: {e}")))?;
    Ok(())
}
