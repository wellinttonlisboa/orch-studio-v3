//! [`SqliteRequestQueueRepository`].

use application::request_queue::ports::RequestQueueRepository;
use application::shared::ports::PortError;
use async_trait::async_trait;
use domain::{ProjectId, QueuedRequest, RequestQueueId, RequestWorkType};
use rusqlite::{OptionalExtension, params};

use crate::shared::database::Database;

/// Requests that wait, in the database of this machine.
pub struct SqliteRequestQueueRepository {
    database: Database,
}

impl SqliteRequestQueueRepository {
    /// Works on the database of this machine.
    #[must_use]
    pub const fn new(database: Database) -> Self {
        Self { database }
    }
}

#[async_trait]
impl RequestQueueRepository for SqliteRequestQueueRepository {
    async fn list(&self) -> Result<Vec<QueuedRequest>, PortError> {
        self.database
            .run(|conn| {
                let mut statement = conn
                    .prepare(
                        "SELECT id, project_id, work_type, provider_slug, prompt, queued_at_unix_ms
                         FROM request_queue ORDER BY queued_at_unix_ms, id",
                    )
                    .map_err(|e| PortError::Repository(e.to_string()))?;
                let rows = statement
                    .query_map([], |row| {
                        Ok((
                            row.get::<_, String>(0)?,
                            row.get::<_, String>(1)?,
                            row.get::<_, String>(2)?,
                            row.get::<_, String>(3)?,
                            row.get::<_, String>(4)?,
                            row.get::<_, i64>(5)?,
                        ))
                    })
                    .map_err(|e| PortError::Repository(e.to_string()))?;
                let mut queued = Vec::new();
                for row in rows {
                    let (id, project_id, work_type, provider_slug, prompt, queued_at) =
                        row.map_err(|e| PortError::Repository(e.to_string()))?;
                    queued.push(QueuedRequest {
                        id: RequestQueueId::new(id).map_err(PortError::rejected)?,
                        project_id: ProjectId::new(project_id).map_err(PortError::rejected)?,
                        work_type: RequestWorkType::parse(&work_type)
                            .map_err(PortError::rejected)?,
                        provider_slug,
                        prompt,
                        queued_at_unix_ms: u64::try_from(queued_at).unwrap_or(0),
                    });
                }
                Ok(queued)
            })
            .await
    }

    async fn get(&self, id: &RequestQueueId) -> Result<Option<QueuedRequest>, PortError> {
        let id = id.as_str().to_owned();
        self.database
            .run(move |conn| {
                let found = conn
                    .query_row(
                        "SELECT id, project_id, work_type, provider_slug, prompt, queued_at_unix_ms
                         FROM request_queue WHERE id = ?1",
                        params![id],
                        |row| {
                            Ok((
                                row.get::<_, String>(0)?,
                                row.get::<_, String>(1)?,
                                row.get::<_, String>(2)?,
                                row.get::<_, String>(3)?,
                                row.get::<_, String>(4)?,
                                row.get::<_, i64>(5)?,
                            ))
                        },
                    )
                    .optional()
                    .map_err(|e| PortError::Repository(e.to_string()))?;
                found
                    .map(|(id, project_id, work_type, provider_slug, prompt, queued_at)| {
                        Ok(QueuedRequest {
                            id: RequestQueueId::new(id).map_err(PortError::rejected)?,
                            project_id: ProjectId::new(project_id).map_err(PortError::rejected)?,
                            work_type: RequestWorkType::parse(&work_type)
                                .map_err(PortError::rejected)?,
                            provider_slug,
                            prompt,
                            queued_at_unix_ms: u64::try_from(queued_at).unwrap_or(0),
                        })
                    })
                    .transpose()
            })
            .await
    }

    async fn save(&self, request: &QueuedRequest) -> Result<(), PortError> {
        let id = request.id.as_str().to_owned();
        let project_id = request.project_id.as_str().to_owned();
        let work_type = request.work_type.as_str().to_owned();
        let provider_slug = request.provider_slug.clone();
        let prompt = request.prompt.clone();
        let queued_at = i64::try_from(request.queued_at_unix_ms).unwrap_or(i64::MAX);
        self.database
            .run(move |conn| {
                conn.execute(
                    "INSERT INTO request_queue
                     (id, project_id, work_type, provider_slug, prompt, queued_at_unix_ms)
                     VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
                    params![id, project_id, work_type, provider_slug, prompt, queued_at],
                )
                .map_err(|e| PortError::Repository(e.to_string()))?;
                Ok(())
            })
            .await
    }

    async fn delete(&self, id: &RequestQueueId) -> Result<(), PortError> {
        let id = id.as_str().to_owned();
        self.database
            .run(move |conn| {
                conn.execute("DELETE FROM request_queue WHERE id = ?1", params![id])
                    .map_err(|e| PortError::Repository(e.to_string()))?;
                Ok(())
            })
            .await
    }
}
