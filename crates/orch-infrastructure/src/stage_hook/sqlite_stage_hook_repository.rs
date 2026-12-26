//! SQLite [`StageHookRepository`].

use std::path::{Path, PathBuf};

use orch_application::shared::ports::PortError;
use orch_application::stage_hook::ports::StageHookRepository;
use orch_domain::{CardStage, HookTiming, StageHook, StageHookCreateParams, StageHookId};
use rusqlite::{Connection, Row, params};

use crate::shared::rename_first_stage;

const SCHEMA_VERSION: u32 = 2;

pub struct SqliteStageHookRepository {
    db_path: PathBuf,
}

impl SqliteStageHookRepository {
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
        CREATE TABLE IF NOT EXISTS stage_hook_meta (
            key TEXT PRIMARY KEY NOT NULL,
            value TEXT NOT NULL
        );
        CREATE TABLE IF NOT EXISTS stage_hooks (
            id TEXT PRIMARY KEY NOT NULL,
            project_id TEXT,
            stage TEXT NOT NULL,
            timing TEXT NOT NULL,
            name TEXT NOT NULL,
            command TEXT NOT NULL,
            timeout_secs INTEGER NOT NULL,
            fail_closed INTEGER NOT NULL,
            enabled INTEGER NOT NULL
        );
        ",
    )
    .map_err(|e| PortError::Repository(format!("schema: {e}")))?;
    let version: i64 = conn
        .query_row(
            "SELECT CAST(value AS INTEGER) FROM stage_hook_meta WHERE key = \'schema_version\'",
            [],
            |row| row.get(0),
        )
        .unwrap_or(0);
    if version == 1 {
        rename_first_stage(&conn, "stage_hooks", "stage")?;
    }
    if version < i64::from(SCHEMA_VERSION) {
        conn.execute(
            "INSERT OR REPLACE INTO stage_hook_meta (key, value) VALUES ('schema_version', ?1)",
            params![SCHEMA_VERSION.to_string()],
        )
        .map_err(|e| PortError::Repository(format!("meta: {e}")))?;
    }
    Ok(conn)
}

fn row_to_hook(row: &Row<'_>) -> rusqlite::Result<StageHook> {
    let id_raw: String = row.get(0)?;
    let project_id: Option<String> = row.get(1)?;
    let stage_raw: String = row.get(2)?;
    let timing_raw: String = row.get(3)?;
    let name: String = row.get(4)?;
    let command: String = row.get(5)?;
    let timeout_secs: i64 = row.get(6)?;
    let fail_closed: i64 = row.get(7)?;
    let enabled: i64 = row.get(8)?;
    let id = StageHookId::new(id_raw)
        .map_err(|e| rusqlite::Error::ToSqlConversionFailure(Box::new(e)))?;
    let stage =
        CardStage::from_work_token(&stage_raw).ok_or_else(|| rusqlite::Error::InvalidQuery)?;
    let timing =
        HookTiming::from_str_token(&timing_raw).ok_or_else(|| rusqlite::Error::InvalidQuery)?;
    StageHook::new(StageHookCreateParams {
        id,
        project_id,
        stage,
        timing,
        name,
        command,
        timeout_secs: timeout_secs as u64,
        fail_closed: fail_closed != 0,
        enabled: enabled != 0,
    })
    .map_err(|e| rusqlite::Error::ToSqlConversionFailure(Box::new(e)))
}

fn list_blocking(
    path: &Path,
    project_id: Option<&str>,
    stage: Option<CardStage>,
    timing: Option<HookTiming>,
) -> Result<Vec<StageHook>, PortError> {
    let conn = open(path)?;
    let mut sql = String::from(
        "SELECT id, project_id, stage, timing, name, command, timeout_secs, fail_closed, enabled \
         FROM stage_hooks WHERE 1=1",
    );
    let mut binds: Vec<String> = Vec::new();
    if let Some(pid) = project_id {
        sql.push_str(" AND (project_id IS NULL OR project_id = ?)");
        binds.push(pid.to_owned());
    } else {
        sql.push_str(" AND project_id IS NULL");
    }
    if let Some(step) = stage {
        sql.push_str(" AND stage = ?");
        binds.push(step.as_str().to_owned());
    }
    if let Some(t) = timing {
        sql.push_str(" AND timing = ?");
        binds.push(t.as_str().to_owned());
    }
    sql.push_str(" ORDER BY project_id IS NOT NULL, name");
    let mut stmt = conn.prepare(&sql).map_err(|e| PortError::Repository(e.to_string()))?;
    let rows = match binds.len() {
        0 => stmt.query_map([], row_to_hook),
        1 => stmt.query_map(params![binds[0]], row_to_hook),
        2 => stmt.query_map(params![binds[0], binds[1]], row_to_hook),
        3 => stmt.query_map(params![binds[0], binds[1], binds[2]], row_to_hook),
        _ => return Err(PortError::Repository("invalid bind count".into())),
    }
    .map_err(|e| PortError::Repository(e.to_string()))?;
    let mut out = Vec::new();
    for row in rows {
        out.push(row.map_err(|e| PortError::Repository(e.to_string()))?);
    }
    Ok(out)
}

fn upsert_blocking(path: &Path, hook: &StageHook) -> Result<(), PortError> {
    let conn = open(path)?;
    let timeout_i64 = i64::try_from(hook.timeout_secs())
        .map_err(|_| PortError::Repository("timeout_secs out of range".into()))?;
    conn.execute(
        "INSERT INTO stage_hooks (
            id, project_id, stage, timing, name, command, timeout_secs, fail_closed, enabled
        ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)
        ON CONFLICT(id) DO UPDATE SET
            project_id = excluded.project_id,
            stage = excluded.stage,
            timing = excluded.timing,
            name = excluded.name,
            command = excluded.command,
            timeout_secs = excluded.timeout_secs,
            fail_closed = excluded.fail_closed,
            enabled = excluded.enabled",
        params![
            hook.id().as_str(),
            hook.project_id(),
            hook.stage().as_str(),
            hook.timing().as_str(),
            hook.name(),
            hook.command(),
            timeout_i64,
            i64::from(hook.fail_closed()),
            i64::from(hook.enabled()),
        ],
    )
    .map_err(|e| PortError::Repository(e.to_string()))?;
    Ok(())
}

fn delete_blocking(path: &Path, hook_id: &StageHookId) -> Result<(), PortError> {
    let conn = open(path)?;
    let changed = conn
        .execute("DELETE FROM stage_hooks WHERE id = ?1", params![hook_id.as_str()])
        .map_err(|e| PortError::Repository(e.to_string()))?;
    if changed == 0 {
        return Err(PortError::Validation("stage hook not found".into()));
    }
    Ok(())
}

#[async_trait::async_trait]
impl StageHookRepository for SqliteStageHookRepository {
    async fn list(
        &self,
        project_id: Option<&str>,
        stage: Option<CardStage>,
        timing: Option<HookTiming>,
    ) -> Result<Vec<StageHook>, PortError> {
        let path = self.db_path.clone();
        let project = project_id.map(str::to_owned);
        tokio::task::spawn_blocking(move || list_blocking(&path, project.as_deref(), stage, timing))
            .await
            .map_err(|e| PortError::Repository(format!("join list hooks: {e}")))?
    }

    async fn upsert(&self, hook: &StageHook) -> Result<(), PortError> {
        let path = self.db_path.clone();
        let snapshot = hook.clone();
        tokio::task::spawn_blocking(move || upsert_blocking(&path, &snapshot))
            .await
            .map_err(|e| PortError::Repository(format!("join upsert hook: {e}")))?
    }

    async fn delete(&self, hook_id: &StageHookId) -> Result<(), PortError> {
        let path = self.db_path.clone();
        let id = hook_id.clone();
        tokio::task::spawn_blocking(move || delete_blocking(&path, &id))
            .await
            .map_err(|e| PortError::Repository(format!("join delete hook: {e}")))?
    }
}
