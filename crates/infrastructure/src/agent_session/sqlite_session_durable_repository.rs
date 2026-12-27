//! SQLite durable session store.

use application::agent_session::ports::{SessionCheckpointRepository, SideChatRepository};
use application::shared::ports::PortError;
use async_trait::async_trait;
use domain::{
    AgentSessionId, AgentSessionMessageRole, SessionCheckpoint, SessionCheckpointId,
    SideChatMessage,
};
use rusqlite::params;

use crate::shared::database::Database;

/// SQLite-backed checkpoints, side chat, and behavior settings.
pub struct SqliteSessionDurableRepository {
    database: Database,
}

impl SqliteSessionDurableRepository {
    /// Works on the database of this machine.
    #[must_use]
    pub const fn new(database: Database) -> Self {
        Self { database }
    }
}

fn parse_changed_files(json: &str) -> Result<Vec<String>, PortError> {
    serde_json::from_str(json)
        .map_err(|e| PortError::Repository(format!("changed_files json: {e}")))
}

#[async_trait]
impl SessionCheckpointRepository for SqliteSessionDurableRepository {
    async fn list(&self, session_id: &AgentSessionId) -> Result<Vec<SessionCheckpoint>, PortError> {
        let database = self.database.clone();
        let sid = session_id.as_str().to_owned();
        tokio::task::spawn_blocking(move || list_checkpoints_blocking(&database, &sid))
            .await
            .map_err(|e| PortError::Repository(format!("join checkpoints: {e}")))?
    }

    async fn save(&self, checkpoint: &SessionCheckpoint) -> Result<(), PortError> {
        let database = self.database.clone();
        let row = checkpoint.clone();
        tokio::task::spawn_blocking(move || save_checkpoint_blocking(&database, &row))
            .await
            .map_err(|e| PortError::Repository(format!("join save checkpoint: {e}")))?
    }

    async fn forget(&self, session_id: &AgentSessionId) -> Result<(), PortError> {
        let id = session_id.as_str().to_owned();
        self.database
            .run(move |conn| {
                conn.execute("DELETE FROM session_checkpoints WHERE session_id = ?1", [id])
                    .map(drop)
                    .map_err(|e| PortError::Repository(e.to_string()))
            })
            .await
    }

    async fn get(
        &self,
        session_id: &AgentSessionId,
        checkpoint_id: &SessionCheckpointId,
    ) -> Result<Option<SessionCheckpoint>, PortError> {
        let database = self.database.clone();
        let sid = session_id.as_str().to_owned();
        let cid = checkpoint_id.as_str().to_owned();
        tokio::task::spawn_blocking(move || get_checkpoint_blocking(&database, &sid, &cid))
            .await
            .map_err(|e| PortError::Repository(format!("join get checkpoint: {e}")))?
    }
}

#[async_trait]
impl SideChatRepository for SqliteSessionDurableRepository {
    async fn list(&self, session_id: &AgentSessionId) -> Result<Vec<SideChatMessage>, PortError> {
        let database = self.database.clone();
        let sid = session_id.as_str().to_owned();
        tokio::task::spawn_blocking(move || list_side_blocking(&database, &sid))
            .await
            .map_err(|e| PortError::Repository(format!("join side list: {e}")))?
    }

    async fn append(
        &self,
        session_id: &AgentSessionId,
        message: &SideChatMessage,
    ) -> Result<(), PortError> {
        let database = self.database.clone();
        let sid = session_id.as_str().to_owned();
        let message = message.clone();
        tokio::task::spawn_blocking(move || append_side_blocking(&database, &sid, &message))
            .await
            .map_err(|e| PortError::Repository(format!("join side append: {e}")))?
    }
}

fn list_checkpoints_blocking(
    database: &Database,
    session_id: &str,
) -> Result<Vec<SessionCheckpoint>, PortError> {
    let conn = database.open()?;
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

fn save_checkpoint_blocking(
    database: &Database,
    checkpoint: &SessionCheckpoint,
) -> Result<(), PortError> {
    let conn = database.open()?;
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
    database: &Database,
    session_id: &str,
    checkpoint_id: &str,
) -> Result<Option<SessionCheckpoint>, PortError> {
    let conn = database.open()?;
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

fn list_side_blocking(
    database: &Database,
    session_id: &str,
) -> Result<Vec<SideChatMessage>, PortError> {
    let conn = database.open()?;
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
    database: &Database,
    session_id: &str,
    message: &SideChatMessage,
) -> Result<(), PortError> {
    let conn = database.open()?;
    conn.execute(
        "INSERT INTO side_chat_messages (session_id, role, content, created_at_unix_ms)
         VALUES (?1, ?2, ?3, ?4)",
        params![session_id, message.role.as_str(), message.content, message.created_at_unix_ms,],
    )
    .map_err(|e| PortError::Repository(format!("insert side: {e}")))?;
    Ok(())
}
