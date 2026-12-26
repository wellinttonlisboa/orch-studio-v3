//! SQLite [`VerificationGateRepository`].

use std::path::{Path, PathBuf};

use orch_application::shared::ports::PortError;
use orch_application::verification::ports::VerificationGateRepository;
use orch_domain::{
    CardStage, ProjectId, StopLimits, VerificationGate, VerificationGateCreateParams,
    VerificationGateId,
};
use rusqlite::{Connection, Row, params};

use crate::shared::rename_first_stage;

const SCHEMA_VERSION: u32 = 2;

pub struct SqliteVerificationGateRepository {
    db_path: PathBuf,
}

impl SqliteVerificationGateRepository {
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
        CREATE TABLE IF NOT EXISTS verification_gate_meta (
            key TEXT PRIMARY KEY NOT NULL,
            value TEXT NOT NULL
        );
        CREATE TABLE IF NOT EXISTS verification_gates (
            id TEXT PRIMARY KEY NOT NULL,
            project_id TEXT NOT NULL,
            stage TEXT NOT NULL,
            name TEXT NOT NULL,
            command TEXT NOT NULL,
            max_attempts INTEGER NOT NULL,
            no_progress_window INTEGER NOT NULL,
            timeout_secs INTEGER NOT NULL,
            enabled INTEGER NOT NULL,
            blocking INTEGER NOT NULL,
            rubric_json TEXT NOT NULL
        );
        ",
    )
    .map_err(|e| PortError::Repository(format!("schema: {e}")))?;
    let version: i64 = conn
        .query_row(
            "SELECT CAST(value AS INTEGER) FROM verification_gate_meta WHERE key = \'schema_version\'",
            [],
            |row| row.get(0),
        )
        .unwrap_or(0);
    if version == 1 {
        rename_first_stage(&conn, "verification_gates", "stage")?;
    }
    if version < i64::from(SCHEMA_VERSION) {
        conn.execute(
            "INSERT OR REPLACE INTO verification_gate_meta (key, value) VALUES ('schema_version', ?1)",
            params![SCHEMA_VERSION.to_string()],
        )
        .map_err(|e| PortError::Repository(format!("meta: {e}")))?;
    }
    Ok(conn)
}

fn row_to_gate(row: &Row<'_>) -> rusqlite::Result<VerificationGate> {
    let id_raw: String = row.get(0)?;
    let project_raw: String = row.get(1)?;
    let stage_raw: String = row.get(2)?;
    let name: String = row.get(3)?;
    let command: String = row.get(4)?;
    let max_attempts: i64 = row.get(5)?;
    let no_progress_window: i64 = row.get(6)?;
    let timeout_secs: i64 = row.get(7)?;
    let enabled: i64 = row.get(8)?;
    let blocking: i64 = row.get(9)?;
    let rubric_json: String = row.get(10)?;
    let id = VerificationGateId::new(id_raw)
        .map_err(|e| rusqlite::Error::ToSqlConversionFailure(Box::new(e)))?;
    let project_id = ProjectId::new(project_raw)
        .map_err(|e| rusqlite::Error::ToSqlConversionFailure(Box::new(e)))?;
    let stage =
        CardStage::from_work_token(&stage_raw).ok_or_else(|| rusqlite::Error::InvalidQuery)?;
    let stop_limits =
        StopLimits::new(max_attempts as u32, no_progress_window as u32, timeout_secs as u64)
            .map_err(|e| rusqlite::Error::ToSqlConversionFailure(Box::new(e)))?;
    let rubric_criteria: Vec<String> = serde_json::from_str(&rubric_json)
        .map_err(|e| rusqlite::Error::ToSqlConversionFailure(Box::new(e)))?;
    VerificationGate::new(VerificationGateCreateParams {
        id,
        project_id,
        stage,
        name,
        command,
        stop_limits,
        enabled: enabled != 0,
        blocking: blocking != 0,
        rubric_criteria,
    })
    .map_err(|e| rusqlite::Error::ToSqlConversionFailure(Box::new(e)))
}

fn list_blocking(
    path: &Path,
    project_id: &ProjectId,
    stage: Option<CardStage>,
) -> Result<Vec<VerificationGate>, PortError> {
    let conn = open(path)?;
    let mut out = Vec::new();
    if let Some(step) = stage {
        let stage_token = step.as_str();
        let mut stmt = conn
            .prepare(
                "SELECT id, project_id, stage, name, command, max_attempts, no_progress_window, \
                 timeout_secs, enabled, blocking, rubric_json FROM verification_gates \
                 WHERE project_id = ?1 AND stage = ?2 ORDER BY name",
            )
            .map_err(|e| PortError::Repository(e.to_string()))?;
        let rows = stmt
            .query_map(params![project_id.as_str(), stage_token], row_to_gate)
            .map_err(|e| PortError::Repository(e.to_string()))?;
        for row in rows {
            out.push(row.map_err(|e| PortError::Repository(e.to_string()))?);
        }
    } else {
        let mut stmt = conn
            .prepare(
                "SELECT id, project_id, stage, name, command, max_attempts, no_progress_window, \
                 timeout_secs, enabled, blocking, rubric_json FROM verification_gates \
                 WHERE project_id = ?1 ORDER BY stage, name",
            )
            .map_err(|e| PortError::Repository(e.to_string()))?;
        let rows = stmt
            .query_map(params![project_id.as_str()], row_to_gate)
            .map_err(|e| PortError::Repository(e.to_string()))?;
        for row in rows {
            out.push(row.map_err(|e| PortError::Repository(e.to_string()))?);
        }
    }
    Ok(out)
}

fn get_blocking(
    path: &Path,
    project_id: &ProjectId,
    gate_id: &VerificationGateId,
) -> Result<Option<VerificationGate>, PortError> {
    let conn = open(path)?;
    let mut stmt = conn
        .prepare(
            "SELECT id, project_id, stage, name, command, max_attempts, no_progress_window, \
             timeout_secs, enabled, blocking, rubric_json FROM verification_gates \
             WHERE project_id = ?1 AND id = ?2",
        )
        .map_err(|e| PortError::Repository(e.to_string()))?;
    let mut rows = stmt
        .query_map(params![project_id.as_str(), gate_id.as_str()], row_to_gate)
        .map_err(|e| PortError::Repository(e.to_string()))?;
    rows.next().transpose().map_err(|e| PortError::Repository(e.to_string()))
}

fn upsert_blocking(path: &Path, gate: &VerificationGate) -> Result<(), PortError> {
    let conn = open(path)?;
    let rubric_json = serde_json::to_string(gate.rubric_criteria())
        .map_err(|e| PortError::Repository(e.to_string()))?;
    let limits = gate.stop_limits();
    let timeout_i64 = i64::try_from(limits.timeout_secs())
        .map_err(|_| PortError::Repository("timeout_secs out of range".into()))?;
    conn.execute(
        "INSERT INTO verification_gates (
            id, project_id, stage, name, command, max_attempts, no_progress_window, timeout_secs,
            enabled, blocking, rubric_json
        ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)
        ON CONFLICT(id) DO UPDATE SET
            project_id = excluded.project_id,
            stage = excluded.stage,
            name = excluded.name,
            command = excluded.command,
            max_attempts = excluded.max_attempts,
            no_progress_window = excluded.no_progress_window,
            timeout_secs = excluded.timeout_secs,
            enabled = excluded.enabled,
            blocking = excluded.blocking,
            rubric_json = excluded.rubric_json",
        params![
            gate.id().as_str(),
            gate.project_id().as_str(),
            gate.stage().as_str(),
            gate.name(),
            gate.command(),
            i64::from(limits.max_attempts()),
            i64::from(limits.no_progress_window()),
            timeout_i64,
            i64::from(gate.enabled()),
            i64::from(gate.blocking()),
            rubric_json,
        ],
    )
    .map_err(|e| PortError::Repository(e.to_string()))?;
    Ok(())
}

fn delete_blocking(
    path: &Path,
    project_id: &ProjectId,
    gate_id: &VerificationGateId,
) -> Result<(), PortError> {
    let conn = open(path)?;
    let changed = conn
        .execute(
            "DELETE FROM verification_gates WHERE project_id = ?1 AND id = ?2",
            params![project_id.as_str(), gate_id.as_str()],
        )
        .map_err(|e| PortError::Repository(e.to_string()))?;
    if changed == 0 {
        return Err(PortError::Validation("verification gate not found".into()));
    }
    Ok(())
}

#[async_trait::async_trait]
impl VerificationGateRepository for SqliteVerificationGateRepository {
    async fn list(
        &self,
        project_id: &ProjectId,
        stage: Option<CardStage>,
    ) -> Result<Vec<VerificationGate>, PortError> {
        let path = self.db_path.clone();
        let project = project_id.clone();
        tokio::task::spawn_blocking(move || list_blocking(&path, &project, stage))
            .await
            .map_err(|e| PortError::Repository(format!("join list gates: {e}")))?
    }

    async fn get(
        &self,
        project_id: &ProjectId,
        gate_id: &VerificationGateId,
    ) -> Result<Option<VerificationGate>, PortError> {
        let path = self.db_path.clone();
        let project = project_id.clone();
        let gate = gate_id.clone();
        tokio::task::spawn_blocking(move || get_blocking(&path, &project, &gate))
            .await
            .map_err(|e| PortError::Repository(format!("join get gate: {e}")))?
    }

    async fn upsert(&self, gate: &VerificationGate) -> Result<(), PortError> {
        let path = self.db_path.clone();
        let snapshot = gate.clone();
        tokio::task::spawn_blocking(move || upsert_blocking(&path, &snapshot))
            .await
            .map_err(|e| PortError::Repository(format!("join upsert gate: {e}")))?
    }

    async fn delete(
        &self,
        project_id: &ProjectId,
        gate_id: &VerificationGateId,
    ) -> Result<(), PortError> {
        let path = self.db_path.clone();
        let project = project_id.clone();
        let gate = gate_id.clone();
        tokio::task::spawn_blocking(move || delete_blocking(&path, &project, &gate))
            .await
            .map_err(|e| PortError::Repository(format!("join delete gate: {e}")))?
    }
}
