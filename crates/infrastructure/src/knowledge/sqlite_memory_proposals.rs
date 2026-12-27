//! [`SqliteMemoryProposals`].

use application::knowledge::ports::MemoryProposals;
use application::shared::ports::PortError;
use domain::{AgentRunOwner, MemoryId, MemoryKind, MemoryProposal, ProjectId};
use rusqlite::{Connection, Row, params};

use crate::shared::database::Database;

/// Proposals in the database of this computer.
pub struct SqliteMemoryProposals {
    database: Database,
}

struct Stored {
    id: String,
    kind: String,
    text: String,
    origin: String,
    replaces: Option<String>,
    created_at_unix_ms: i64,
}

fn failed(error: &rusqlite::Error) -> PortError {
    PortError::Repository(format!("memory proposals: {error}"))
}

fn stored(row: &Row<'_>) -> rusqlite::Result<Stored> {
    Ok(Stored {
        id: row.get(0)?,
        kind: row.get(1)?,
        text: row.get(2)?,
        origin: row.get(3)?,
        replaces: row.get(4)?,
        created_at_unix_ms: row.get(5)?,
    })
}

/// None for one of a newer version.
fn restored(own: Stored) -> Option<MemoryProposal> {
    let id = MemoryId::new(own.id).ok()?;
    let kind = MemoryKind::parse(&own.kind).ok()?;
    let origin = AgentRunOwner::from_key(&own.origin)?;
    let replaces = own.replaces.and_then(|id| MemoryId::new(id).ok());
    MemoryProposal::new(id, kind, &own.text, origin, replaces, own.created_at_unix_ms).ok()
}

fn read(conn: &Connection, project: &str) -> rusqlite::Result<Vec<Stored>> {
    let mut found = conn.prepare(
        "SELECT id, kind, text, origin, replaces, created_at_unix_ms FROM memory_proposals
         WHERE project_id = ?1 ORDER BY created_at_unix_ms DESC, id",
    )?;
    found.query_map([project], stored)?.collect()
}

impl SqliteMemoryProposals {
    /// Uses the database of the app.
    #[must_use]
    pub const fn new(database: Database) -> Self {
        Self { database }
    }
}

#[async_trait::async_trait]
impl MemoryProposals for SqliteMemoryProposals {
    async fn list(&self, project_id: &ProjectId) -> Result<Vec<MemoryProposal>, PortError> {
        let project = project_id.as_str().to_owned();
        let rows =
            self.database.run(move |conn| read(conn, &project).map_err(|e| failed(&e))).await?;
        Ok(rows.into_iter().filter_map(restored).collect())
    }

    async fn save(
        &self,
        project_id: &ProjectId,
        proposal: &MemoryProposal,
    ) -> Result<(), PortError> {
        let (project, own) = (project_id.as_str().to_owned(), proposal.clone());
        self.database
            .run(move |conn| {
                let replaces = own.replaces().map(MemoryId::as_str);
                conn.execute(
                    "INSERT INTO memory_proposals VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)
                     ON CONFLICT (project_id, id) DO UPDATE SET
                         kind = excluded.kind, text = excluded.text",
                    params![
                        project,
                        own.id().as_str(),
                        own.kind().as_str(),
                        own.text(),
                        own.origin().key(),
                        replaces,
                        own.created_at_unix_ms()
                    ],
                )
                .map(|_| ())
                .map_err(|e| failed(&e))
            })
            .await
    }

    async fn delete(&self, project_id: &ProjectId, id: &MemoryId) -> Result<(), PortError> {
        let own = [project_id.as_str().to_owned(), id.as_str().to_owned()];
        let sql = "DELETE FROM memory_proposals WHERE project_id = ?1 AND id = ?2";
        self.database
            .run(move |conn| conn.execute(sql, own).map(|_| ()).map_err(|e| failed(&e)))
            .await
    }
}
