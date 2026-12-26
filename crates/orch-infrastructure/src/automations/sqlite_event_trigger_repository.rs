//! SQLite [`EventTriggerRepository`].

use orch_application::automations::ports::EventTriggerRepository;
use orch_application::shared::ports::PortError;
use orch_domain::{
    AutomationActionKind, AutomationEventKind, CardStage, EventTrigger, EventTriggerCreateParams,
    EventTriggerId,
};
use rusqlite::{Row, params};

use crate::shared::database::Database;

pub struct SqliteEventTriggerRepository {
    database: Database,
}

impl SqliteEventTriggerRepository {
    #[must_use]
    pub const fn new(database: Database) -> Self {
        Self { database }
    }
}

fn row_to_trigger(row: &Row<'_>) -> rusqlite::Result<EventTrigger> {
    let id_raw: String = row.get(0)?;
    let project_id: Option<String> = row.get(1)?;
    let name: String = row.get(2)?;
    let event_kind_raw: String = row.get(3)?;
    let stage_filter_raw: Option<String> = row.get(4)?;
    let action_kind_raw: String = row.get(5)?;
    let action_payload: Option<String> = row.get(6)?;
    let enabled: i64 = row.get(7)?;
    let created_at_unix_ms: i64 = row.get(8)?;
    let updated_at_unix_ms: i64 = row.get(9)?;
    let id = EventTriggerId::new(id_raw)
        .map_err(|e| rusqlite::Error::ToSqlConversionFailure(Box::new(e)))?;
    let event_kind = AutomationEventKind::from_str_token(&event_kind_raw)
        .map_err(|e| rusqlite::Error::ToSqlConversionFailure(Box::new(e)))?;
    let stage_filter = match stage_filter_raw {
        None => None,
        Some(raw) => Some(CardStage::from_work_token(&raw).ok_or(rusqlite::Error::InvalidQuery)?),
    };
    let action_kind = AutomationActionKind::from_str_token(&action_kind_raw)
        .map_err(|e| rusqlite::Error::ToSqlConversionFailure(Box::new(e)))?;
    EventTrigger::new(EventTriggerCreateParams {
        id,
        project_id,
        name,
        event_kind,
        stage_filter,
        action_kind,
        action_payload,
        enabled: enabled != 0,
        created_at_unix_ms,
        updated_at_unix_ms,
    })
    .map_err(|e| rusqlite::Error::ToSqlConversionFailure(Box::new(e)))
}

fn list_blocking(
    database: &Database,
    project_id: Option<&str>,
    event_kind: Option<AutomationEventKind>,
) -> Result<Vec<EventTrigger>, PortError> {
    let conn = database.open()?;
    let mut sql = String::from(
        "SELECT id, project_id, name, event_kind, stage_filter, action_kind, action_payload, \
         enabled, created_at_unix_ms, updated_at_unix_ms FROM event_triggers WHERE 1=1",
    );
    let mut binds: Vec<String> = Vec::new();
    if let Some(pid) = project_id {
        sql.push_str(" AND (project_id IS NULL OR project_id = ?)");
        binds.push(pid.to_owned());
    }
    if let Some(kind) = event_kind {
        sql.push_str(" AND event_kind = ?");
        binds.push(kind.as_str().to_owned());
    }
    sql.push_str(" ORDER BY project_id IS NOT NULL, name");
    let mut stmt = conn.prepare(&sql).map_err(|e| PortError::Repository(e.to_string()))?;
    let rows = match binds.len() {
        0 => stmt.query_map([], row_to_trigger),
        1 => stmt.query_map(params![binds[0]], row_to_trigger),
        2 => stmt.query_map(params![binds[0], binds[1]], row_to_trigger),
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
    id: &EventTriggerId,
) -> Result<Option<EventTrigger>, PortError> {
    let conn = database.open()?;
    let mut stmt = conn
        .prepare(
            "SELECT id, project_id, name, event_kind, stage_filter, action_kind, action_payload, \
             enabled, created_at_unix_ms, updated_at_unix_ms FROM event_triggers WHERE id = ?1",
        )
        .map_err(|e| PortError::Repository(e.to_string()))?;
    let mut rows = stmt
        .query_map(params![id.as_str()], row_to_trigger)
        .map_err(|e| PortError::Repository(e.to_string()))?;
    rows.next().transpose().map_err(|e| PortError::Repository(e.to_string()))
}

fn upsert_blocking(database: &Database, trigger: &EventTrigger) -> Result<(), PortError> {
    let conn = database.open()?;
    conn.execute(
        "INSERT INTO event_triggers (
            id, project_id, name, event_kind, stage_filter, action_kind, action_payload, enabled,
            created_at_unix_ms, updated_at_unix_ms
        ) VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10)
        ON CONFLICT(id) DO UPDATE SET
            project_id = excluded.project_id,
            name = excluded.name,
            event_kind = excluded.event_kind,
            stage_filter = excluded.stage_filter,
            action_kind = excluded.action_kind,
            action_payload = excluded.action_payload,
            enabled = excluded.enabled,
            updated_at_unix_ms = excluded.updated_at_unix_ms",
        params![
            trigger.id().as_str(),
            trigger.project_id(),
            trigger.name(),
            trigger.event_kind().as_str(),
            trigger.stage_filter().map(CardStage::as_str),
            trigger.action_kind().as_str(),
            trigger.action_payload(),
            i64::from(trigger.enabled()),
            trigger.created_at_unix_ms(),
            trigger.updated_at_unix_ms(),
        ],
    )
    .map_err(|e| PortError::Repository(e.to_string()))?;
    Ok(())
}

fn delete_blocking(database: &Database, id: &EventTriggerId) -> Result<(), PortError> {
    let conn = database.open()?;
    let changed = conn
        .execute("DELETE FROM event_triggers WHERE id = ?1", params![id.as_str()])
        .map_err(|e| PortError::Repository(e.to_string()))?;
    if changed == 0 {
        return Err(PortError::Validation("event trigger not found".into()));
    }
    Ok(())
}

#[async_trait::async_trait]
impl EventTriggerRepository for SqliteEventTriggerRepository {
    async fn list(
        &self,
        project_id: Option<&str>,
        event_kind: Option<AutomationEventKind>,
    ) -> Result<Vec<EventTrigger>, PortError> {
        let database = self.database.clone();
        let project = project_id.map(str::to_owned);
        tokio::task::spawn_blocking(move || {
            list_blocking(&database, project.as_deref(), event_kind)
        })
        .await
        .map_err(|e| PortError::Repository(format!("join list triggers: {e}")))?
    }

    async fn find_by_id(&self, id: &EventTriggerId) -> Result<Option<EventTrigger>, PortError> {
        let database = self.database.clone();
        let id = id.clone();
        tokio::task::spawn_blocking(move || find_blocking(&database, &id))
            .await
            .map_err(|e| PortError::Repository(format!("join find trigger: {e}")))?
    }

    async fn upsert(&self, trigger: &EventTrigger) -> Result<(), PortError> {
        let database = self.database.clone();
        let snapshot = trigger.clone();
        tokio::task::spawn_blocking(move || upsert_blocking(&database, &snapshot))
            .await
            .map_err(|e| PortError::Repository(format!("join upsert trigger: {e}")))?
    }

    async fn delete(&self, id: &EventTriggerId) -> Result<(), PortError> {
        let database = self.database.clone();
        let id = id.clone();
        tokio::task::spawn_blocking(move || delete_blocking(&database, &id))
            .await
            .map_err(|e| PortError::Repository(format!("join delete trigger: {e}")))?
    }
}
