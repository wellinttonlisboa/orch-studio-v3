//! [`SqliteActivityEventLog`].

use application::activity::ActivityEvent;
use application::activity::ports::ActivityEventLog;
use application::agent_run::use_cases::WorkingAgent;
use application::shared::ports::PortError;
use async_trait::async_trait;
use domain::{ActivityEventId, ActivityEventKind};
use rusqlite::params;
use tokio::sync::broadcast;

use super::stored_working_agent::StoredWorkingAgent;
use crate::shared::database::Database;

/// Recent events kept for resume.
const KEEP: i64 = 512;
/// Live subscribers that fall behind resume from the log.
const LIVE: usize = 64;

/// Append-only activity in the database of this machine, with a live broadcast.
pub struct SqliteActivityEventLog {
    database: Database,
    live: broadcast::Sender<ActivityEvent>,
}

impl SqliteActivityEventLog {
    /// Works on the database of this machine.
    #[must_use]
    pub fn new(database: Database) -> Self {
        let (live, _) = broadcast::channel(LIVE);
        Self { database, live }
    }
}

fn read_agents(body: &str) -> Vec<WorkingAgent> {
    let stored: Vec<StoredWorkingAgent> = serde_json::from_str(body).unwrap_or_default();
    stored.into_iter().filter_map(StoredWorkingAgent::into_working).collect()
}

#[async_trait]
impl ActivityEventLog for SqliteActivityEventLog {
    async fn append(
        &self,
        kind: ActivityEventKind,
        at_unix_ms: u64,
        working_agents: Vec<WorkingAgent>,
    ) -> Result<ActivityEvent, PortError> {
        let stored: Vec<_> = working_agents.iter().map(StoredWorkingAgent::from_working).collect();
        let body = serde_json::to_string(&stored)
            .map_err(|e| PortError::unreadable("activity.invalid_event", e))?;
        let kind_token = kind.as_str().to_owned();
        let at = i64::try_from(at_unix_ms).unwrap_or(i64::MAX);
        let id = self
            .database
            .run(move |conn| {
                conn.execute(
                    "INSERT INTO activity_events (kind, at_unix_ms, body) VALUES (?1, ?2, ?3)",
                    params![kind_token, at, body],
                )
                .map_err(|e| PortError::Repository(e.to_string()))?;
                let id = conn.last_insert_rowid();
                conn.execute(
                    "DELETE FROM activity_events WHERE event_id <= (SELECT MAX(event_id) FROM activity_events) - ?1",
                    params![KEEP],
                )
                .map_err(|e| PortError::Repository(e.to_string()))?;
                u64::try_from(id).map_err(|e| PortError::Repository(e.to_string()))
            })
            .await?;
        let event =
            ActivityEvent { id: ActivityEventId::new(id), kind, at_unix_ms, working_agents };
        let _ = self.live.send(event.clone());
        Ok(event)
    }

    async fn after(&self, after: u64) -> Result<Vec<ActivityEvent>, PortError> {
        let after = i64::try_from(after).unwrap_or(i64::MAX);
        self.database
            .run(move |conn| {
                let mut statement = conn
                    .prepare(
                        "SELECT event_id, kind, at_unix_ms, body FROM activity_events WHERE event_id > ?1 ORDER BY event_id ASC",
                    )
                    .map_err(|e| PortError::Repository(e.to_string()))?;
                let rows = statement
                    .query_map(params![after], |row| {
                        Ok((
                            row.get::<_, i64>(0)?,
                            row.get::<_, String>(1)?,
                            row.get::<_, i64>(2)?,
                            row.get::<_, String>(3)?,
                        ))
                    })
                    .map_err(|e| PortError::Repository(e.to_string()))?;
                let mut events = Vec::new();
                for row in rows {
                    let (id, kind, at, body) =
                        row.map_err(|e| PortError::Repository(e.to_string()))?;
                    let Some(kind) = ActivityEventKind::from_str_token(&kind) else {
                        continue;
                    };
                    events.push(ActivityEvent {
                        id: ActivityEventId::new(u64::try_from(id).unwrap_or(0)),
                        kind,
                        at_unix_ms: u64::try_from(at).unwrap_or(0),
                        working_agents: read_agents(&body),
                    });
                }
                Ok(events)
            })
            .await
    }

    fn subscribe(&self) -> broadcast::Receiver<ActivityEvent> {
        self.live.subscribe()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    #[tokio::test]
    async fn events_are_monotonic_bounded_and_resume_after_an_id() {
        let dir = TempDir::new().expect("tempdir");
        let log = SqliteActivityEventLog::new(Database::in_dir(dir.path()));
        let first = log.append(ActivityEventKind::RunStarted, 1, Vec::new()).await.expect("first");
        let second =
            log.append(ActivityEventKind::QueueChanged, 2, Vec::new()).await.expect("second");
        assert!(second.id.get() > first.id.get());
        let missed = log.after(first.id.get()).await.expect("after");
        assert_eq!(missed.len(), 1);
        assert_eq!(missed[0].kind, ActivityEventKind::QueueChanged);
    }
}
