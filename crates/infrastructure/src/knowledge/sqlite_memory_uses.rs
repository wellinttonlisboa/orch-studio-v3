//! [`SqliteMemoryUses`].

use application::knowledge::ports::MemoryUses;
use application::shared::ports::PortError;
use domain::{AgentRunOwner, MemoryId, MemoryUse, ProjectId};
use rusqlite::params;

use crate::shared::database::Database;

/// Uses of the memories in the database of this computer.
pub struct SqliteMemoryUses {
    database: Database,
}

fn failed(error: &rusqlite::Error) -> PortError {
    PortError::Repository(format!("memory uses: {error}"))
}

impl SqliteMemoryUses {
    /// Uses the database of the app.
    #[must_use]
    pub const fn new(database: Database) -> Self {
        Self { database }
    }
}

#[async_trait::async_trait]
impl MemoryUses for SqliteMemoryUses {
    async fn add(
        &self,
        project_id: &ProjectId,
        owner: &AgentRunOwner,
        memories: &[MemoryId],
        now_unix_ms: i64,
    ) -> Result<(), PortError> {
        let (project, owner) = (project_id.as_str().to_owned(), owner.key());
        let ids: Vec<_> = memories.iter().map(|own| own.as_str().to_owned()).collect();
        self.database
            .run(move |conn| {
                let mut add = conn
                    .prepare(
                        "INSERT INTO memory_uses (project_id, memory_id, owner, times, last_at_unix_ms)
                         VALUES (?1, ?2, ?3, 1, ?4)
                         ON CONFLICT (project_id, memory_id, owner) DO UPDATE SET
                             times = times + 1, last_at_unix_ms = excluded.last_at_unix_ms",
                    )
                    .map_err(|e| failed(&e))?;
                for id in ids {
                    add.execute(params![project, id, owner, now_unix_ms]).map_err(|e| failed(&e))?;
                }
                Ok(())
            })
            .await
    }

    async fn list(&self, project_id: &ProjectId) -> Result<Vec<MemoryUse>, PortError> {
        let project = project_id.as_str().to_owned();
        let read = move |conn: &rusqlite::Connection| {
            let mut found = conn.prepare(
                "SELECT memory_id, owner, times, last_at_unix_ms FROM memory_uses
                 WHERE project_id = ?1 ORDER BY last_at_unix_ms DESC",
            )?;
            let rows = found.query_map([project], |row| {
                Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?, row.get(2)?, row.get(3)?))
            })?;
            rows.collect::<rusqlite::Result<Vec<_>>>()
        };
        let rows = self.database.run(|conn| read(conn).map_err(|e| failed(&e))).await?;
        let own = rows.into_iter().filter_map(|(id, owner, times, last_at_unix_ms)| {
            let (memory_id, owner) = (MemoryId::new(id).ok()?, AgentRunOwner::from_key(&owner)?);
            Some(MemoryUse { memory_id, owner, times, last_at_unix_ms })
        });
        Ok(own.collect())
    }

    async fn forget(&self, project_id: &ProjectId, id: &MemoryId) -> Result<(), PortError> {
        let own = [project_id.as_str().to_owned(), id.as_str().to_owned()];
        let sql = "DELETE FROM memory_uses WHERE project_id = ?1 AND memory_id = ?2";
        self.database
            .run(move |conn| conn.execute(sql, own).map(|_| ()).map_err(|e| failed(&e)))
            .await
    }
}
