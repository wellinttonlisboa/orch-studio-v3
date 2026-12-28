//! [`SqliteUnansweredSearches`].

use application::knowledge::ports::UnansweredSearches;
use application::shared::ports::PortError;
use domain::{AgentRunOwner, ProjectId, UnansweredSearch};
use rusqlite::{Connection, params};

use crate::shared::database::Database;

/// More than this nobody reads. The oldest go away.
const MOST: u32 = 100;

/// Searches in the database of this computer.
pub struct SqliteUnansweredSearches {
    database: Database,
}

fn failed(error: &rusqlite::Error) -> PortError {
    PortError::Repository(format!("unanswered searches: {error}"))
}

fn words(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ").to_lowercase()
}

impl SqliteUnansweredSearches {
    /// Uses the database of the app.
    #[must_use]
    pub const fn new(database: Database) -> Self {
        Self { database }
    }
}

#[async_trait::async_trait]
impl UnansweredSearches for SqliteUnansweredSearches {
    async fn add(
        &self,
        project_id: &ProjectId,
        owner: &AgentRunOwner,
        text: &str,
        now_unix_ms: i64,
    ) -> Result<(), PortError> {
        let (project, owner) = (project_id.as_str().to_owned(), owner.key());
        let (words, text) = (words(text), text.trim().to_owned());
        let add = move |conn: &Connection| {
            conn.execute(
                "INSERT INTO unanswered_searches
                     (project_id, words, text, owner, times, last_at_unix_ms)
                 VALUES (?1, ?2, ?3, ?4, 1, ?5)
                 ON CONFLICT (project_id, words) DO UPDATE SET times = times + 1,
                     owner = excluded.owner, last_at_unix_ms = excluded.last_at_unix_ms",
                params![project, words, text, owner, now_unix_ms],
            )?;
            conn.execute(
                "DELETE FROM unanswered_searches WHERE project_id = ?1 AND words NOT IN (
                     SELECT words FROM unanswered_searches WHERE project_id = ?1
                     ORDER BY last_at_unix_ms DESC LIMIT ?2)",
                params![project, MOST],
            )
        };
        self.database.run(move |conn| add(conn).map(|_| ()).map_err(|e| failed(&e))).await
    }

    async fn list(&self, project_id: &ProjectId) -> Result<Vec<UnansweredSearch>, PortError> {
        let project = project_id.as_str().to_owned();
        let read = move |conn: &Connection| {
            let mut found = conn.prepare(
                "SELECT text, owner, times, last_at_unix_ms FROM unanswered_searches
                 WHERE project_id = ?1 ORDER BY last_at_unix_ms DESC, words",
            )?;
            let rows = found.query_map([project], |row| {
                Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?, row.get(2)?, row.get(3)?))
            })?;
            rows.collect::<rusqlite::Result<Vec<_>>>()
        };
        let rows = self.database.run(|conn| read(conn).map_err(|e| failed(&e))).await?;
        let own = rows.into_iter().filter_map(|(text, owner, times, last_at_unix_ms)| {
            let owner = AgentRunOwner::from_key(&owner)?;
            Some(UnansweredSearch { text, owner, times, last_at_unix_ms })
        });
        Ok(own.collect())
    }

    async fn forget(&self, project_id: &ProjectId, text: &str) -> Result<(), PortError> {
        let own = [project_id.as_str().to_owned(), words(text)];
        let sql = "DELETE FROM unanswered_searches WHERE project_id = ?1 AND words = ?2";
        self.database
            .run(move |conn| conn.execute(sql, own).map(|_| ()).map_err(|e| failed(&e)))
            .await
    }
}
