//! [`SqliteQueuedMessages`].

use application::agent_session::ports::QueuedMessages;
use application::shared::ports::PortError;
use async_trait::async_trait;
use domain::{AgentSessionId, PermissionCeiling, ProjectId, QueuedMessage};
use rusqlite::{Connection, params};

use crate::shared::database::Database;

/// Messages that wait, in the database of this machine.
pub struct SqliteQueuedMessages {
    database: Database,
}

impl SqliteQueuedMessages {
    /// Works on the database of this machine.
    #[must_use]
    pub const fn new(database: Database) -> Self {
        Self { database }
    }

    async fn run<T: Send + 'static>(
        &self,
        work: impl FnOnce(&Connection) -> rusqlite::Result<T> + Send + 'static,
    ) -> Result<T, PortError> {
        let failed = |e| PortError::Repository(format!("queued messages: {e}"));
        self.database.run(move |conn| work(conn).map_err(failed)).await
    }

    /// `column` is one of this file, never what a person wrote.
    async fn read(
        &self,
        column: &'static str,
        id: String,
    ) -> Result<Vec<QueuedMessage>, PortError> {
        type Row = (String, String, String, String, String);
        let rows: Vec<Row> = self
            .run(move |conn| {
                conn.prepare(&format!(
                    "SELECT id, session_id, content, provider, permission FROM queued_messages
                     WHERE {column} = ?1 ORDER BY session_id, place"
                ))?
                .query_map([id], |row| {
                    Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?, row.get(4)?))
                })?
                .collect()
            })
            .await?;
        let read = |(id, session, content, provider, permission): Row| {
            let session = AgentSessionId::new(session).ok()?;
            let permission = PermissionCeiling::from_str_token(&permission).ok()?;
            QueuedMessage::new(id, session, &content, provider, permission).ok()
        };
        Ok(rows.into_iter().filter_map(read).collect())
    }
}

#[async_trait]
impl QueuedMessages for SqliteQueuedMessages {
    async fn of_project(&self, project_id: &ProjectId) -> Result<Vec<QueuedMessage>, PortError> {
        self.read("project_id", project_id.as_str().to_owned()).await
    }

    async fn of(&self, session_id: &AgentSessionId) -> Result<Vec<QueuedMessage>, PortError> {
        self.read("session_id", session_id.as_str().to_owned()).await
    }

    async fn add(&self, project_id: &ProjectId, message: &QueuedMessage) -> Result<(), PortError> {
        let (project_id, message) = (project_id.as_str().to_owned(), message.clone());
        self.run(move |conn| {
            conn.execute(
                "INSERT INTO queued_messages
                 (id, project_id, session_id, place, provider, permission, content)
                 VALUES (?1, ?2, ?3, (SELECT COALESCE(MAX(place), 0) + 1 FROM queued_messages
                     WHERE session_id = ?3), ?4, ?5, ?6)",
                params![
                    message.id(),
                    project_id,
                    message.session_id().as_str(),
                    message.provider_slug(),
                    message.permission_ceiling().as_str(),
                    message.content(),
                ],
            )
            .map(drop)
        })
        .await
    }

    async fn rewrite(
        &self,
        session_id: &AgentSessionId,
        id: &str,
        content: &str,
    ) -> Result<bool, PortError> {
        let own = [session_id.as_str(), id, content].map(str::to_owned);
        self.run(move |conn| {
            let sql = "UPDATE queued_messages SET content = ?3 WHERE session_id = ?1 AND id = ?2";
            Ok(conn.execute(sql, own)? > 0)
        })
        .await
    }

    async fn remove(&self, session_id: &AgentSessionId, id: &str) -> Result<bool, PortError> {
        let own = [session_id.as_str(), id].map(str::to_owned);
        self.run(move |conn| {
            let sql = "DELETE FROM queued_messages WHERE session_id = ?1 AND id = ?2";
            Ok(conn.execute(sql, own)? > 0)
        })
        .await
    }

    async fn reorder(&self, session_id: &AgentSessionId, ids: &[String]) -> Result<(), PortError> {
        let (session_id, ids) = (session_id.as_str().to_owned(), ids.to_vec());
        self.run(move |conn| {
            let all = conn.unchecked_transaction()?;
            let many = i64::try_from(ids.len()).unwrap_or(i64::MAX);
            all.execute(
                "UPDATE queued_messages SET place = place + ?2 WHERE session_id = ?1",
                params![session_id, many],
            )?;
            for (place, id) in (1_i64..).zip(&ids) {
                all.execute(
                    "UPDATE queued_messages SET place = ?3 WHERE session_id = ?1 AND id = ?2",
                    params![session_id, id, place],
                )?;
            }
            all.commit()
        })
        .await
    }

    async fn forget(&self, session_id: &AgentSessionId) -> Result<(), PortError> {
        let own = session_id.as_str().to_owned();
        self.run(move |conn| {
            conn.execute("DELETE FROM queued_messages WHERE session_id = ?1", [own]).map(drop)
        })
        .await
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn the_queue_keeps_the_order_that_the_person_gave() {
        let dir = tempfile::TempDir::new().expect("dir");
        let queue = SqliteQueuedMessages::new(Database::in_dir(dir.path()));
        let project = ProjectId::new("p").expect("id");
        let session = AgentSessionId::new("s").expect("id");
        for id in ["a", "b", "c"] {
            let ceiling = PermissionCeiling::ReadOnly;
            let own = QueuedMessage::new(id.into(), session.clone(), id, "cli".into(), ceiling);
            queue.add(&project, &own.expect("message")).await.expect("add");
        }
        let texts = async || {
            let own = queue.of(&session).await.expect("read");
            own.iter().map(|own| own.content().to_owned()).collect::<Vec<_>>()
        };
        // `a` was not on the screen of who changed the order.
        queue.reorder(&session, &["c".to_owned(), "b".to_owned()]).await.expect("reorder");
        assert_eq!(texts().await, ["c", "b", "a"]);
        assert!(queue.rewrite(&session, "b", "new").await.expect("rewrite"));
        assert!(queue.remove(&session, "c").await.expect("remove"));
        assert!(!queue.remove(&session, "c").await.expect("remove"));
        assert_eq!(texts().await, ["new", "a"]);
        assert_eq!(queue.of_project(&project).await.expect("read").len(), 2);
        queue.forget(&session).await.expect("forget");
        assert!(texts().await.is_empty());
    }
}
