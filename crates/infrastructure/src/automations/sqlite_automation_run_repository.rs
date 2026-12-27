//! SQLite [`AutomationRunRepository`].

use crate::shared::database::{Database, read_activity_text, write_activity_text};
use application::automations::ports::{AutomationRunListCriteria, AutomationRunRepository};
use application::shared::ports::PortError;
use domain::{
    AutomationActionKind, AutomationRun, AutomationRunCreateParams, AutomationRunId,
    AutomationRunStatus, AutomationSourceKind,
};
use rusqlite::{Row, params};

pub struct SqliteAutomationRunRepository {
    database: Database,
}

impl SqliteAutomationRunRepository {
    #[must_use]
    pub const fn new(database: Database) -> Self {
        Self { database }
    }
}

fn row_to_run(row: &Row<'_>) -> rusqlite::Result<AutomationRun> {
    let id_raw: String = row.get(0)?;
    let source_kind_raw: String = row.get(1)?;
    let source_id: String = row.get(2)?;
    let source_name: String = row.get(3)?;
    let project_id: Option<String> = row.get(4)?;
    let action_kind_raw: String = row.get(5)?;
    let status_raw: String = row.get(6)?;
    let summary: String = row.get(7)?;
    let duration_ms: i64 = row.get(8)?;
    let started_at_unix_ms: i64 = row.get(9)?;
    let finished_at_unix_ms: i64 = row.get(10)?;
    let id = AutomationRunId::new(id_raw)
        .map_err(|e| rusqlite::Error::ToSqlConversionFailure(Box::new(e)))?;
    let source_kind = AutomationSourceKind::from_str_token(&source_kind_raw)
        .map_err(|e| rusqlite::Error::ToSqlConversionFailure(Box::new(e)))?;
    let action_kind = AutomationActionKind::from_str_token(&action_kind_raw)
        .map_err(|e| rusqlite::Error::ToSqlConversionFailure(Box::new(e)))?;
    let status = AutomationRunStatus::from_str_token(&status_raw)
        .map_err(|e| rusqlite::Error::ToSqlConversionFailure(Box::new(e)))?;
    let duration_ms = u64::try_from(duration_ms).map_err(|_| rusqlite::Error::InvalidQuery)?;
    AutomationRun::new(AutomationRunCreateParams {
        id,
        source_kind,
        source_id,
        source_name,
        project_id,
        action_kind,
        status,
        summary: read_activity_text(summary),
        duration_ms,
        started_at_unix_ms,
        finished_at_unix_ms,
    })
    .map_err(|e| rusqlite::Error::ToSqlConversionFailure(Box::new(e)))
}

fn record_blocking(database: &Database, run: &AutomationRun) -> Result<(), PortError> {
    let conn = database.open()?;
    let duration_i64 = i64::try_from(run.duration_ms())
        .map_err(|_| PortError::Repository("duration_ms out of range".into()))?;
    conn.execute(
        "INSERT INTO automation_runs (
            id, source_kind, source_id, source_name, project_id, action_kind, status, summary,
            duration_ms, started_at_unix_ms, finished_at_unix_ms
        ) VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11)",
        params![
            run.id().as_str(),
            run.source_kind().as_str(),
            run.source_id(),
            run.source_name(),
            run.project_id(),
            run.action_kind().as_str(),
            run.status().as_str(),
            write_activity_text(run.summary()),
            duration_i64,
            run.started_at_unix_ms(),
            run.finished_at_unix_ms(),
        ],
    )
    .map_err(|e| PortError::Repository(e.to_string()))?;
    Ok(())
}

fn list_blocking(
    database: &Database,
    criteria: &AutomationRunListCriteria,
) -> Result<Vec<AutomationRun>, PortError> {
    let conn = database.open()?;
    let mut sql = String::from(
        "SELECT id, source_kind, source_id, source_name, project_id, action_kind, status, summary, \
         duration_ms, started_at_unix_ms, finished_at_unix_ms FROM automation_runs WHERE 1=1",
    );
    let mut binds: Vec<String> = Vec::new();
    if let Some(pid) = criteria.project_id.as_deref() {
        sql.push_str(" AND project_id = ?");
        binds.push(pid.to_owned());
    }
    if let Some(kind) = criteria.source_kind {
        sql.push_str(" AND source_kind = ?");
        binds.push(kind.as_str().to_owned());
    }
    sql.push_str(" ORDER BY started_at_unix_ms DESC LIMIT ?");
    binds.push(criteria.limit.to_string());
    let mut stmt = conn.prepare(&sql).map_err(|e| PortError::Repository(e.to_string()))?;
    let rows = match binds.len() {
        1 => stmt.query_map(params![binds[0]], row_to_run),
        2 => stmt.query_map(params![binds[0], binds[1]], row_to_run),
        3 => stmt.query_map(params![binds[0], binds[1], binds[2]], row_to_run),
        _ => return Err(PortError::Repository("invalid bind count".into())),
    }
    .map_err(|e| PortError::Repository(e.to_string()))?;
    let mut out = Vec::new();
    for row in rows {
        out.push(row.map_err(|e| PortError::Repository(e.to_string()))?);
    }
    Ok(out)
}

fn find_blocking(
    database: &Database,
    id: &AutomationRunId,
) -> Result<Option<AutomationRun>, PortError> {
    let conn = database.open()?;
    let mut stmt = conn
        .prepare(
            "SELECT id, source_kind, source_id, source_name, project_id, action_kind, status, summary, \
             duration_ms, started_at_unix_ms, finished_at_unix_ms FROM automation_runs WHERE id = ?1",
        )
        .map_err(|e| PortError::Repository(e.to_string()))?;
    let mut rows = stmt
        .query_map(params![id.as_str()], row_to_run)
        .map_err(|e| PortError::Repository(e.to_string()))?;
    rows.next().transpose().map_err(|e| PortError::Repository(e.to_string()))
}

#[async_trait::async_trait]
impl AutomationRunRepository for SqliteAutomationRunRepository {
    async fn record(&self, run: &AutomationRun) -> Result<(), PortError> {
        let database = self.database.clone();
        let snapshot = run.clone();
        tokio::task::spawn_blocking(move || record_blocking(&database, &snapshot))
            .await
            .map_err(|e| PortError::Repository(format!("join record run: {e}")))?
    }

    async fn list(
        &self,
        criteria: &AutomationRunListCriteria,
    ) -> Result<Vec<AutomationRun>, PortError> {
        let database = self.database.clone();
        let criteria = criteria.clone();
        tokio::task::spawn_blocking(move || list_blocking(&database, &criteria))
            .await
            .map_err(|e| PortError::Repository(format!("join list runs: {e}")))?
    }

    async fn find_by_id(&self, id: &AutomationRunId) -> Result<Option<AutomationRun>, PortError> {
        let database = self.database.clone();
        let id = id.clone();
        tokio::task::spawn_blocking(move || find_blocking(&database, &id))
            .await
            .map_err(|e| PortError::Repository(format!("join find run: {e}")))?
    }
}
