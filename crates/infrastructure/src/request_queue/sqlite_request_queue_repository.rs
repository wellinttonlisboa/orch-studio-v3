//! [`SqliteRequestQueueRepository`].

use application::request_queue::ports::RequestQueueRepository;
use application::shared::ports::PortError;
use async_trait::async_trait;
use domain::{
    ProjectId, QueuedAttachment, QueuedRequest, RequestQueueId, RequestQueueStatus, RequestWorkType,
};
use rusqlite::{OptionalExtension, params};

use super::stored_queued_attachment::StoredQueuedAttachment;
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

const COLUMNS: &str = "id, project_id, work_type, provider_slug, prompt, queued_at_unix_ms, \
     model_id, reasoning_effort, permission_ceiling, attachments_json, status, failure_code, \
     failure_subject";

type Row = (
    String,
    String,
    String,
    String,
    String,
    i64,
    Option<String>,
    Option<String>,
    String,
    String,
    String,
    Option<String>,
    Option<String>,
);

fn read_row(row: &rusqlite::Row<'_>) -> rusqlite::Result<Row> {
    Ok((
        row.get(0)?,
        row.get(1)?,
        row.get(2)?,
        row.get(3)?,
        row.get(4)?,
        row.get(5)?,
        row.get(6)?,
        row.get(7)?,
        row.get(8)?,
        row.get(9)?,
        row.get(10)?,
        row.get(11)?,
        row.get(12)?,
    ))
}

fn request_of(row: Row) -> Result<QueuedRequest, PortError> {
    let (
        id,
        project_id,
        work_type,
        provider_slug,
        prompt,
        queued_at,
        model_id,
        reasoning_effort,
        permission_ceiling,
        attachments_json,
        status,
        failure_code,
        failure_subject,
    ) = row;
    let stored: Vec<StoredQueuedAttachment> =
        serde_json::from_str(&attachments_json).unwrap_or_default();
    let attachments: Vec<QueuedAttachment> = stored.into_iter().map(Into::into).collect();
    Ok(QueuedRequest {
        id: RequestQueueId::new(id).map_err(PortError::rejected)?,
        project_id: ProjectId::new(project_id).map_err(PortError::rejected)?,
        work_type: RequestWorkType::parse(&work_type).map_err(PortError::rejected)?,
        provider_slug,
        prompt,
        model_id,
        reasoning_effort,
        permission_ceiling,
        attachments,
        status: RequestQueueStatus::parse(&status).map_err(PortError::rejected)?,
        failure_code,
        failure_subject,
        queued_at_unix_ms: u64::try_from(queued_at).unwrap_or(0),
    })
}

#[async_trait]
impl RequestQueueRepository for SqliteRequestQueueRepository {
    async fn list(&self) -> Result<Vec<QueuedRequest>, PortError> {
        self.database
            .run(|conn| {
                let sql =
                    format!("SELECT {COLUMNS} FROM request_queue ORDER BY queued_at_unix_ms, id");
                let mut statement =
                    conn.prepare(&sql).map_err(|e| PortError::Repository(e.to_string()))?;
                let rows = statement
                    .query_map([], read_row)
                    .map_err(|e| PortError::Repository(e.to_string()))?;
                let mut queued = Vec::new();
                for row in rows {
                    queued
                        .push(request_of(row.map_err(|e| PortError::Repository(e.to_string()))?)?);
                }
                Ok(queued)
            })
            .await
    }

    async fn get(&self, id: &RequestQueueId) -> Result<Option<QueuedRequest>, PortError> {
        let id = id.as_str().to_owned();
        self.database
            .run(move |conn| {
                let sql = format!("SELECT {COLUMNS} FROM request_queue WHERE id = ?1");
                let found = conn
                    .query_row(&sql, params![id], read_row)
                    .optional()
                    .map_err(|e| PortError::Repository(e.to_string()))?;
                found.map(request_of).transpose()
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
        let model_id = request.model_id.clone();
        let reasoning_effort = request.reasoning_effort.clone();
        let permission_ceiling = request.permission_ceiling.clone();
        let stored: Vec<StoredQueuedAttachment> =
            request.attachments.iter().map(Into::into).collect();
        let attachments_json =
            serde_json::to_string(&stored).map_err(|e| PortError::Repository(e.to_string()))?;
        let status = request.status.as_str().to_owned();
        let failure_code = request.failure_code.clone();
        let failure_subject = request.failure_subject.clone();
        self.database
            .run(move |conn| {
                conn.execute(
                    "INSERT OR REPLACE INTO request_queue
                     (id, project_id, work_type, provider_slug, prompt, queued_at_unix_ms,
                      model_id, reasoning_effort, permission_ceiling, attachments_json, status,
                      failure_code, failure_subject)
                     VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13)",
                    params![
                        id,
                        project_id,
                        work_type,
                        provider_slug,
                        prompt,
                        queued_at,
                        model_id,
                        reasoning_effort,
                        permission_ceiling,
                        attachments_json,
                        status,
                        failure_code,
                        failure_subject
                    ],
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
