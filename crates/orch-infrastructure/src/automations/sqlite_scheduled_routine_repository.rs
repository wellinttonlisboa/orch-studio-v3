//! SQLite [`ScheduledRoutineRepository`].

use orch_application::automations::ports::ScheduledRoutineRepository;
use orch_application::shared::ports::PortError;
use orch_domain::{
    AutomationActionKind, CronExpression, ScheduledRoutine, ScheduledRoutineCreateParams,
    ScheduledRoutineId,
};
use rusqlite::{Row, params};

use crate::shared::database::Database;

pub struct SqliteScheduledRoutineRepository {
    database: Database,
}

impl SqliteScheduledRoutineRepository {
    #[must_use]
    pub const fn new(database: Database) -> Self {
        Self { database }
    }
}

fn row_to_routine(row: &Row<'_>) -> rusqlite::Result<ScheduledRoutine> {
    let id_raw: String = row.get(0)?;
    let project_id: Option<String> = row.get(1)?;
    let name: String = row.get(2)?;
    let cron_raw: String = row.get(3)?;
    let action_kind_raw: String = row.get(4)?;
    let action_payload: Option<String> = row.get(5)?;
    let enabled: i64 = row.get(6)?;
    let last_run_at_unix_ms: Option<i64> = row.get(7)?;
    let next_run_at_unix_ms: Option<i64> = row.get(8)?;
    let created_at_unix_ms: i64 = row.get(9)?;
    let updated_at_unix_ms: i64 = row.get(10)?;
    let id = ScheduledRoutineId::new(id_raw)
        .map_err(|e| rusqlite::Error::ToSqlConversionFailure(Box::new(e)))?;
    let cron_expression = CronExpression::parse(cron_raw)
        .map_err(|e| rusqlite::Error::ToSqlConversionFailure(Box::new(e)))?;
    let action_kind = AutomationActionKind::from_str_token(&action_kind_raw)
        .map_err(|e| rusqlite::Error::ToSqlConversionFailure(Box::new(e)))?;
    ScheduledRoutine::new(ScheduledRoutineCreateParams {
        id,
        project_id,
        name,
        cron_expression,
        action_kind,
        action_payload,
        enabled: enabled != 0,
        last_run_at_unix_ms,
        next_run_at_unix_ms,
        created_at_unix_ms,
        updated_at_unix_ms,
    })
    .map_err(|e| rusqlite::Error::ToSqlConversionFailure(Box::new(e)))
}

fn list_blocking(
    database: &Database,
    project_id: Option<&str>,
) -> Result<Vec<ScheduledRoutine>, PortError> {
    let conn = database.open()?;
    let mut sql = String::from(
        "SELECT id, project_id, name, cron_expression, action_kind, action_payload, enabled, \
         last_run_at_unix_ms, next_run_at_unix_ms, created_at_unix_ms, updated_at_unix_ms \
         FROM scheduled_routines WHERE 1=1",
    );
    let mut binds: Vec<String> = Vec::new();
    if let Some(pid) = project_id {
        sql.push_str(" AND (project_id IS NULL OR project_id = ?)");
        binds.push(pid.to_owned());
    }
    sql.push_str(" ORDER BY project_id IS NOT NULL, name");
    let mut stmt = conn.prepare(&sql).map_err(|e| PortError::Repository(e.to_string()))?;
    let rows = match binds.len() {
        0 => stmt.query_map([], row_to_routine),
        1 => stmt.query_map(params![binds[0]], row_to_routine),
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
    id: &ScheduledRoutineId,
) -> Result<Option<ScheduledRoutine>, PortError> {
    let conn = database.open()?;
    let mut stmt = conn
        .prepare(
            "SELECT id, project_id, name, cron_expression, action_kind, action_payload, enabled, \
             last_run_at_unix_ms, next_run_at_unix_ms, created_at_unix_ms, updated_at_unix_ms \
             FROM scheduled_routines WHERE id = ?1",
        )
        .map_err(|e| PortError::Repository(e.to_string()))?;
    let mut rows = stmt
        .query_map(params![id.as_str()], row_to_routine)
        .map_err(|e| PortError::Repository(e.to_string()))?;
    rows.next().transpose().map_err(|e| PortError::Repository(e.to_string()))
}

fn upsert_blocking(database: &Database, routine: &ScheduledRoutine) -> Result<(), PortError> {
    let conn = database.open()?;
    conn.execute(
        "INSERT INTO scheduled_routines (
            id, project_id, name, cron_expression, action_kind, action_payload, enabled,
            last_run_at_unix_ms, next_run_at_unix_ms, created_at_unix_ms, updated_at_unix_ms
        ) VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11)
        ON CONFLICT(id) DO UPDATE SET
            project_id = excluded.project_id,
            name = excluded.name,
            cron_expression = excluded.cron_expression,
            action_kind = excluded.action_kind,
            action_payload = excluded.action_payload,
            enabled = excluded.enabled,
            last_run_at_unix_ms = excluded.last_run_at_unix_ms,
            next_run_at_unix_ms = excluded.next_run_at_unix_ms,
            updated_at_unix_ms = excluded.updated_at_unix_ms",
        params![
            routine.id().as_str(),
            routine.project_id(),
            routine.name(),
            routine.cron_expression().as_str(),
            routine.action_kind().as_str(),
            routine.action_payload(),
            i64::from(routine.enabled()),
            routine.last_run_at_unix_ms(),
            routine.next_run_at_unix_ms(),
            routine.created_at_unix_ms(),
            routine.updated_at_unix_ms(),
        ],
    )
    .map_err(|e| PortError::Repository(e.to_string()))?;
    Ok(())
}

fn delete_blocking(database: &Database, id: &ScheduledRoutineId) -> Result<(), PortError> {
    let conn = database.open()?;
    let changed = conn
        .execute("DELETE FROM scheduled_routines WHERE id = ?1", params![id.as_str()])
        .map_err(|e| PortError::Repository(e.to_string()))?;
    if changed == 0 {
        return Err(PortError::Validation("scheduled routine not found".into()));
    }
    Ok(())
}

#[async_trait::async_trait]
impl ScheduledRoutineRepository for SqliteScheduledRoutineRepository {
    async fn list(&self, project_id: Option<&str>) -> Result<Vec<ScheduledRoutine>, PortError> {
        let database = self.database.clone();
        let project = project_id.map(str::to_owned);
        tokio::task::spawn_blocking(move || list_blocking(&database, project.as_deref()))
            .await
            .map_err(|e| PortError::Repository(format!("join list routines: {e}")))?
    }

    async fn find_by_id(
        &self,
        id: &ScheduledRoutineId,
    ) -> Result<Option<ScheduledRoutine>, PortError> {
        let database = self.database.clone();
        let id = id.clone();
        tokio::task::spawn_blocking(move || find_blocking(&database, &id))
            .await
            .map_err(|e| PortError::Repository(format!("join find routine: {e}")))?
    }

    async fn upsert(&self, routine: &ScheduledRoutine) -> Result<(), PortError> {
        let database = self.database.clone();
        let snapshot = routine.clone();
        tokio::task::spawn_blocking(move || upsert_blocking(&database, &snapshot))
            .await
            .map_err(|e| PortError::Repository(format!("join upsert routine: {e}")))?
    }

    async fn delete(&self, id: &ScheduledRoutineId) -> Result<(), PortError> {
        let database = self.database.clone();
        let id = id.clone();
        tokio::task::spawn_blocking(move || delete_blocking(&database, &id))
            .await
            .map_err(|e| PortError::Repository(format!("join delete routine: {e}")))?
    }
}
