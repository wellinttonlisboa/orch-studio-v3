//! SQLite [`VerificationRunRepository`].

use std::path::{Path, PathBuf};

use orch_application::shared::ports::PortError;
use orch_application::verification::ports::VerificationRunRepository;
use orch_domain::{
    CardId, CardStage, GateAttempt, GateOutcome, VerificationGateId, VerificationRun,
    VerificationRunCreateParams, VerificationRunId,
};
use rusqlite::{Connection, Row, params};

use crate::shared::rename_first_stage;

const SCHEMA_VERSION: u32 = 2;

pub struct SqliteVerificationRunRepository {
    db_path: PathBuf,
}

impl SqliteVerificationRunRepository {
    #[must_use]
    pub fn with_db_path(db_path: PathBuf) -> Self {
        Self { db_path }
    }
}

#[derive(serde::Serialize, serde::Deserialize)]
struct AttemptJson {
    attempt_number: u32,
    exit_code: i32,
    output_hash: String,
    summary_excerpt: String,
    duration_ms: i64,
    passed: bool,
    outcome: String,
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
        CREATE TABLE IF NOT EXISTS verification_run_meta (
            key TEXT PRIMARY KEY NOT NULL,
            value TEXT NOT NULL
        );
        CREATE TABLE IF NOT EXISTS verification_runs (
            run_id TEXT PRIMARY KEY NOT NULL,
            project_id TEXT NOT NULL,
            card_id TEXT NOT NULL,
            gate_id TEXT NOT NULL,
            stage TEXT NOT NULL,
            outcome TEXT NOT NULL,
            attempts_json TEXT NOT NULL,
            started_at_unix_ms INTEGER NOT NULL,
            finished_at_unix_ms INTEGER NOT NULL
        );
        ",
    )
    .map_err(|e| PortError::Repository(format!("schema: {e}")))?;
    let version: i64 = conn
        .query_row(
            "SELECT CAST(value AS INTEGER) FROM verification_run_meta WHERE key = \'schema_version\'",
            [],
            |row| row.get(0),
        )
        .unwrap_or(0);
    if version == 1 {
        rename_first_stage(&conn, "verification_runs", "stage")?;
    }
    if version < i64::from(SCHEMA_VERSION) {
        conn.execute(
            "INSERT OR REPLACE INTO verification_run_meta (key, value) VALUES ('schema_version', ?1)",
            params![SCHEMA_VERSION.to_string()],
        )
        .map_err(|e| PortError::Repository(format!("meta: {e}")))?;
    }
    Ok(conn)
}

fn attempts_to_json(attempts: &[GateAttempt]) -> Result<String, PortError> {
    let rows: Vec<AttemptJson> = attempts
        .iter()
        .map(|a| AttemptJson {
            attempt_number: a.attempt_number(),
            exit_code: a.exit_code(),
            output_hash: a.output_hash().to_owned(),
            summary_excerpt: a.summary_excerpt().to_owned(),
            duration_ms: a.duration_ms(),
            passed: a.passed(),
            outcome: a.outcome().as_str().to_owned(),
        })
        .collect();
    serde_json::to_string(&rows).map_err(|e| PortError::Repository(e.to_string()))
}

fn attempts_from_json(raw: &str) -> Result<Vec<GateAttempt>, PortError> {
    let rows: Vec<AttemptJson> =
        serde_json::from_str(raw).map_err(|e| PortError::Repository(e.to_string()))?;
    let mut out = Vec::with_capacity(rows.len());
    for row in rows {
        let outcome = GateOutcome::from_str_token(&row.outcome)
            .ok_or_else(|| PortError::Repository(format!("invalid outcome: {}", row.outcome)))?;
        out.push(
            GateAttempt::new(
                row.attempt_number,
                row.exit_code,
                row.output_hash,
                row.summary_excerpt,
                row.duration_ms,
                row.passed,
                outcome,
            )
            .map_err(|e| PortError::Repository(e.to_string()))?,
        );
    }
    Ok(out)
}

fn row_to_run(row: &Row<'_>) -> rusqlite::Result<VerificationRun> {
    let run_id_raw: String = row.get(0)?;
    let card_raw: String = row.get(2)?;
    let gate_raw: String = row.get(3)?;
    let stage_raw: String = row.get(4)?;
    let outcome_raw: String = row.get(5)?;
    let attempts_json: String = row.get(6)?;
    let started_at: i64 = row.get(7)?;
    let finished_at: i64 = row.get(8)?;
    let run_id = VerificationRunId::new(run_id_raw)
        .map_err(|e| rusqlite::Error::ToSqlConversionFailure(Box::new(e)))?;
    let card_id =
        CardId::new(card_raw).map_err(|e| rusqlite::Error::ToSqlConversionFailure(Box::new(e)))?;
    let gate_id = VerificationGateId::new(gate_raw)
        .map_err(|e| rusqlite::Error::ToSqlConversionFailure(Box::new(e)))?;
    let stage =
        CardStage::from_work_token(&stage_raw).ok_or_else(|| rusqlite::Error::InvalidQuery)?;
    let outcome =
        GateOutcome::from_str_token(&outcome_raw).ok_or_else(|| rusqlite::Error::InvalidQuery)?;
    let attempts = attempts_from_json(&attempts_json)
        .map_err(|e| rusqlite::Error::ToSqlConversionFailure(Box::new(e)))?;
    VerificationRun::new(VerificationRunCreateParams {
        run_id,
        card_id,
        gate_id,
        stage,
        attempts,
        outcome,
        started_at_unix_ms: started_at,
        finished_at_unix_ms: finished_at,
    })
    .map_err(|e| rusqlite::Error::ToSqlConversionFailure(Box::new(e)))
}

fn save_blocking(
    path: &Path,
    project_id: &orch_domain::ProjectId,
    run: &VerificationRun,
) -> Result<(), PortError> {
    let conn = open(path)?;
    let attempts_json = attempts_to_json(run.attempts())?;
    conn.execute(
        "INSERT INTO verification_runs (
            run_id, project_id, card_id, gate_id, stage, outcome, attempts_json,
            started_at_unix_ms, finished_at_unix_ms
        ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)
        ON CONFLICT(run_id) DO UPDATE SET
            outcome = excluded.outcome,
            attempts_json = excluded.attempts_json,
            finished_at_unix_ms = excluded.finished_at_unix_ms",
        params![
            run.run_id().as_str(),
            project_id.as_str(),
            run.card_id().as_str(),
            run.gate_id().as_str(),
            run.stage().as_str(),
            run.outcome().as_str(),
            attempts_json,
            run.started_at_unix_ms(),
            run.finished_at_unix_ms(),
        ],
    )
    .map_err(|e| PortError::Repository(e.to_string()))?;
    Ok(())
}

fn list_blocking(
    path: &Path,
    project_id: &orch_domain::ProjectId,
    card_id: &CardId,
    stage: Option<CardStage>,
) -> Result<Vec<VerificationRun>, PortError> {
    let conn = open(path)?;
    let mut out = Vec::new();
    if let Some(step) = stage {
        let stage_token = step.as_str();
        let mut stmt = conn
            .prepare(
                "SELECT run_id, project_id, card_id, gate_id, stage, outcome, attempts_json, \
                 started_at_unix_ms, finished_at_unix_ms FROM verification_runs \
                 WHERE project_id = ?1 AND card_id = ?2 AND stage = ?3 \
                 ORDER BY finished_at_unix_ms DESC",
            )
            .map_err(|e| PortError::Repository(e.to_string()))?;
        let rows = stmt
            .query_map(params![project_id.as_str(), card_id.as_str(), stage_token], row_to_run)
            .map_err(|e| PortError::Repository(e.to_string()))?;
        for row in rows {
            out.push(row.map_err(|e| PortError::Repository(e.to_string()))?);
        }
    } else {
        let mut stmt = conn
            .prepare(
                "SELECT run_id, project_id, card_id, gate_id, stage, outcome, attempts_json, \
                 started_at_unix_ms, finished_at_unix_ms FROM verification_runs \
                 WHERE project_id = ?1 AND card_id = ?2 ORDER BY finished_at_unix_ms DESC",
            )
            .map_err(|e| PortError::Repository(e.to_string()))?;
        let rows = stmt
            .query_map(params![project_id.as_str(), card_id.as_str()], row_to_run)
            .map_err(|e| PortError::Repository(e.to_string()))?;
        for row in rows {
            out.push(row.map_err(|e| PortError::Repository(e.to_string()))?);
        }
    }
    Ok(out)
}

#[async_trait::async_trait]
impl VerificationRunRepository for SqliteVerificationRunRepository {
    async fn save(
        &self,
        project_id: &orch_domain::ProjectId,
        run: &VerificationRun,
    ) -> Result<(), PortError> {
        let path = self.db_path.clone();
        let project = project_id.clone();
        let snapshot = run.clone();
        tokio::task::spawn_blocking(move || save_blocking(&path, &project, &snapshot))
            .await
            .map_err(|e| PortError::Repository(format!("join save run: {e}")))?
    }

    async fn list_for_card(
        &self,
        project_id: &orch_domain::ProjectId,
        card_id: &CardId,
        stage: Option<CardStage>,
    ) -> Result<Vec<VerificationRun>, PortError> {
        let path = self.db_path.clone();
        let project = project_id.clone();
        let card = card_id.clone();
        tokio::task::spawn_blocking(move || list_blocking(&path, &project, &card, stage))
            .await
            .map_err(|e| PortError::Repository(format!("join list runs: {e}")))?
    }
}
