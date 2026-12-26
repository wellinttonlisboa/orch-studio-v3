//! SQLite [`StageHookExecutionRepository`].

use std::path::{Path, PathBuf};

use orch_application::shared::ports::PortError;
use orch_application::stage_hook::ports::StageHookExecutionRepository;
use orch_domain::{
    CardId, CardStage, HookTiming, ProjectId, StageHookExecution, StageHookExecutionCreateParams,
    StageHookId,
};
use rusqlite::{Connection, Row, params};

use crate::shared::rename_first_stage;

const SCHEMA_VERSION: u32 = 2;

pub struct SqliteStageHookExecutionRepository {
    db_path: PathBuf,
}

impl SqliteStageHookExecutionRepository {
    #[must_use]
    pub fn with_db_path(db_path: PathBuf) -> Self {
        Self { db_path }
    }
}

fn open(path: &Path) -> Result<Connection, PortError> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)
            .map_err(|e| PortError::Repository(format!("mkdir {}: {e}", parent.display())))?;
    }
    let conn = Connection::open(path)
        .map_err(|e| PortError::Repository(format!("open sqlite {}: {e}", path.display())))?;
    conn.execute_batch(
        "
        CREATE TABLE IF NOT EXISTS stage_hook_execution_meta (
            key TEXT PRIMARY KEY NOT NULL,
            value TEXT NOT NULL
        );
        CREATE TABLE IF NOT EXISTS stage_hook_executions (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            project_id TEXT NOT NULL,
            hook_id TEXT NOT NULL,
            card_id TEXT NOT NULL,
            stage TEXT NOT NULL,
            timing TEXT NOT NULL,
            exit_code INTEGER NOT NULL,
            stdout_excerpt TEXT NOT NULL,
            stderr_excerpt TEXT NOT NULL,
            duration_ms INTEGER NOT NULL,
            succeeded INTEGER NOT NULL,
            executed_at_unix_ms INTEGER NOT NULL
        );
        ",
    )
    .map_err(|e| PortError::Repository(format!("schema: {e}")))?;
    let version: i64 = conn
        .query_row(
            "SELECT CAST(value AS INTEGER) FROM stage_hook_execution_meta WHERE key = \'schema_version\'",
            [],
            |row| row.get(0),
        )
        .unwrap_or(0);
    if version == 1 {
        rename_first_stage(&conn, "stage_hook_executions", "stage")?;
    }
    if version < i64::from(SCHEMA_VERSION) {
        conn.execute(
            "INSERT OR REPLACE INTO stage_hook_execution_meta (key, value) VALUES ('schema_version', ?1)",
            params![SCHEMA_VERSION.to_string()],
        )
        .map_err(|e| PortError::Repository(format!("meta: {e}")))?;
    }
    Ok(conn)
}

fn row_to_execution(row: &Row<'_>) -> rusqlite::Result<StageHookExecution> {
    let hook_raw: String = row.get(1)?;
    let card_raw: String = row.get(2)?;
    let stage_raw: String = row.get(3)?;
    let timing_raw: String = row.get(4)?;
    let exit_code: i32 = row.get(5)?;
    let stdout: String = row.get(6)?;
    let stderr: String = row.get(7)?;
    let duration_ms: i64 = row.get(8)?;
    let succeeded: i64 = row.get(9)?;
    let executed_at: i64 = row.get(10)?;
    let hook_id = StageHookId::new(hook_raw)
        .map_err(|e| rusqlite::Error::ToSqlConversionFailure(Box::new(e)))?;
    let card_id =
        CardId::new(card_raw).map_err(|e| rusqlite::Error::ToSqlConversionFailure(Box::new(e)))?;
    let stage =
        CardStage::from_work_token(&stage_raw).ok_or_else(|| rusqlite::Error::InvalidQuery)?;
    let timing =
        HookTiming::from_str_token(&timing_raw).ok_or_else(|| rusqlite::Error::InvalidQuery)?;
    StageHookExecution::new(StageHookExecutionCreateParams {
        hook_id,
        card_id,
        stage,
        timing,
        exit_code,
        stdout_excerpt: stdout,
        stderr_excerpt: stderr,
        duration_ms,
        succeeded: succeeded != 0,
        executed_at_unix_ms: executed_at,
    })
    .map_err(|e| rusqlite::Error::ToSqlConversionFailure(Box::new(e)))
}

fn record_blocking(
    path: &Path,
    project_id: &ProjectId,
    execution: &StageHookExecution,
) -> Result<(), PortError> {
    let conn = open(path)?;
    conn.execute(
        "INSERT INTO stage_hook_executions (
            project_id, hook_id, card_id, stage, timing, exit_code, stdout_excerpt, stderr_excerpt,
            duration_ms, succeeded, executed_at_unix_ms
        ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)",
        params![
            project_id.as_str(),
            execution.hook_id().as_str(),
            execution.card_id().as_str(),
            execution.stage().as_str(),
            execution.timing().as_str(),
            execution.exit_code(),
            execution.stdout_excerpt(),
            execution.stderr_excerpt(),
            execution.duration_ms(),
            i64::from(execution.succeeded()),
            execution.executed_at_unix_ms(),
        ],
    )
    .map_err(|e| PortError::Repository(e.to_string()))?;
    Ok(())
}

fn list_blocking(
    path: &Path,
    project_id: &ProjectId,
    card_id: &CardId,
    limit: u32,
) -> Result<Vec<StageHookExecution>, PortError> {
    let conn = open(path)?;
    let mut stmt = conn
        .prepare(
            "SELECT id, hook_id, card_id, stage, timing, exit_code, stdout_excerpt, stderr_excerpt, \
             duration_ms, succeeded, executed_at_unix_ms FROM stage_hook_executions \
             WHERE project_id = ?1 AND card_id = ?2 ORDER BY executed_at_unix_ms DESC LIMIT ?3",
        )
        .map_err(|e| PortError::Repository(e.to_string()))?;
    let rows = stmt
        .query_map(
            params![project_id.as_str(), card_id.as_str(), i64::from(limit)],
            row_to_execution,
        )
        .map_err(|e| PortError::Repository(e.to_string()))?;
    let mut out = Vec::new();
    for row in rows {
        out.push(row.map_err(|e| PortError::Repository(e.to_string()))?);
    }
    Ok(out)
}

#[async_trait::async_trait]
impl StageHookExecutionRepository for SqliteStageHookExecutionRepository {
    async fn record(
        &self,
        project_id: &ProjectId,
        execution: &StageHookExecution,
    ) -> Result<(), PortError> {
        let path = self.db_path.clone();
        let project = project_id.clone();
        let snapshot = execution.clone();
        tokio::task::spawn_blocking(move || record_blocking(&path, &project, &snapshot))
            .await
            .map_err(|e| PortError::Repository(format!("join record hook exec: {e}")))?
    }

    async fn list_for_card(
        &self,
        project_id: &ProjectId,
        card_id: &CardId,
        limit: u32,
    ) -> Result<Vec<StageHookExecution>, PortError> {
        let path = self.db_path.clone();
        let project = project_id.clone();
        let card = card_id.clone();
        tokio::task::spawn_blocking(move || list_blocking(&path, &project, &card, limit))
            .await
            .map_err(|e| PortError::Repository(format!("join list hook exec: {e}")))?
    }
}
